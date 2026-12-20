//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphSpec, SourceModuleSpec};
use crate::imports::{Json_op_assign_Value_ref_527df, __libcpp_verbose_abort_87ddb};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::heap_statistics::HeapStatistics_SpaceStatistics;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_8_StrongPersistentPolicy,
};
use crate::include::v8_function::Function;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__algorithm::move_::__Cr_move__T_T_T_118_fe517;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d, distance_iterator,
};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
    __wrap_iter_DictionaryEntry_string_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_string_view_ptr, op_eq_194,
};
use crate::lib::__memory::allocate_at_least::{
    __Cr___allocate_at_least_T_usize_45_a6fd3, __Cr___allocate_at_least_T_usize_45_d375d,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_375c, allocator_3db1, allocator_75ea, allocator_77ff, allocator_AnyInvocable_fn,
    allocator_DictionaryEntry_string, allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_ce71,
    allocator_optional_ASTNode, allocator_pair_f64_usize, allocator_pair_vector_i32_vector_i32, allocator_tuple_string,
    allocator_tuple_tuple_CopyableAny,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_00ca, allocator_traits_a3f5, allocator_traits_allocator_Global_Function,
    allocator_traits_allocator_Matcher_Node_ptr, allocator_traits_allocator_PersistentMap_i32_i32,
    allocator_traits_allocator_TracedReference_Object, allocator_traits_allocator_optional_i32,
    allocator_traits_allocator_tuple_CopyableAny, allocator_traits_allocator_tuple_ModuleGraphSpec,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_allocator_tuple_vector_Module,
    allocator_traits_b670, allocator_traits_f702, allocator_traits_ff4b,
};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_TestInfo_012c5, __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b,
    __Cr_shared_ptr_TestInfo_22a01, __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7,
    __Cr_shared_ptr_TestInfo_32115, __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626,
    __Cr_shared_ptr_TestInfo_47978, __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c,
    __Cr_shared_ptr_TestInfo_58c94, __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d,
    __Cr_shared_ptr_TestInfo_8fbc1, __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa,
    __Cr_shared_ptr_TestInfo_9a36f, __Cr_shared_ptr_TestInfo_a4087, __Cr_shared_ptr_TestInfo_a4fb9,
    __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03, __Cr_shared_ptr_TestInfo_acf37,
    __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c, __Cr_shared_ptr_TestInfo_d00de,
    __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5, __Cr_shared_ptr_TestInfo_e090a,
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3,
};
use crate::lib::__memory::temp_value::{__temp_value, __temp_value_string_view_45dd};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CompactableCustomSpace_b43ea, __Cr_unique_ptr_CompactableCustomSpace_e458b,
    __Cr_unique_ptr_CompactableCustomSpace_f9513, unique_ptr_6b6d, unique_ptr_9903, unique_ptr_CachedData,
    unique_ptr_CompactableCustomSpaceForSampler, unique_ptr_ConcurrentAllocationThread,
    unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpace1, unique_ptr_CustomSpace2, unique_ptr_CustomSpaceBase,
    unique_ptr_CustomSpaceForTest, unique_ptr_DefaultCompactableCustomSpace, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_NotCompactableCustomSpace,
    unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7,
    unique_ptr_c5fa,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_4213_34213, __Cr___split_buffer_size_layout_7ae8_d7ae8,
    __split_buffer_21ff, __split_buffer_5b4d, __split_buffer_7d83, __split_buffer_8334,
    __split_buffer_AnyInvocable_fn_7b9a, __split_buffer_Matcher_u16_ref_0fb9, __split_buffer_Matcher_u32_ref_1a64,
    __split_buffer_Matcher_u8_ref_4f84, __split_buffer_b19e, __split_buffer_cea7, __split_buffer_e277,
    __split_buffer_e7e6, __split_buffer_fe6c, __split_buffer_i32_1aae, __split_buffer_i32_9647,
    __split_buffer_optional_ASTNode_dbb1, __split_buffer_pair_f64_usize_4792, __split_buffer_size_layout_0036,
    __split_buffer_size_layout_00ca, __split_buffer_size_layout_02cb, __split_buffer_size_layout_0491,
    __split_buffer_size_layout_04d8, __split_buffer_size_layout_04e4, __split_buffer_size_layout_0956,
    __split_buffer_size_layout_09b0, __split_buffer_size_layout_0ae7, __split_buffer_size_layout_0d47,
    __split_buffer_size_layout_0d63, __split_buffer_size_layout_0e77, __split_buffer_size_layout_132c,
    __split_buffer_size_layout_1376, __split_buffer_size_layout_1403, __split_buffer_size_layout_150c,
    __split_buffer_size_layout_18e9, __split_buffer_size_layout_19de, __split_buffer_size_layout_1af0,
    __split_buffer_size_layout_1d76, __split_buffer_size_layout_1e35, __split_buffer_size_layout_1e9b,
    __split_buffer_size_layout_20fc, __split_buffer_size_layout_2271, __split_buffer_size_layout_27cb,
    __split_buffer_size_layout_2beb, __split_buffer_size_layout_3581, __split_buffer_size_layout_358c,
    __split_buffer_size_layout_35f7, __split_buffer_size_layout_37cc, __split_buffer_size_layout_39e2,
    __split_buffer_size_layout_3a03, __split_buffer_size_layout_3c82, __split_buffer_size_layout_3da7,
    __split_buffer_size_layout_3f42, __split_buffer_size_layout_3f8c, __split_buffer_size_layout_43cb,
    __split_buffer_size_layout_4445, __split_buffer_size_layout_4496, __split_buffer_size_layout_49ad,
    __split_buffer_size_layout_4a94, __split_buffer_size_layout_513d, __split_buffer_size_layout_5212,
    __split_buffer_size_layout_5240, __split_buffer_size_layout_52ae, __split_buffer_size_layout_52c6,
    __split_buffer_size_layout_5663, __split_buffer_size_layout_5781, __split_buffer_size_layout_5876,
    __split_buffer_size_layout_59b6, __split_buffer_size_layout_5e5d, __split_buffer_size_layout_5f43,
    __split_buffer_size_layout_6309, __split_buffer_size_layout_64df, __split_buffer_size_layout_659c,
    __split_buffer_size_layout_6846, __split_buffer_size_layout_6aae, __split_buffer_size_layout_6c02,
    __split_buffer_size_layout_6c23, __split_buffer_size_layout_6d1e, __split_buffer_size_layout_6fe3,
    __split_buffer_size_layout_7163, __split_buffer_size_layout_7195, __split_buffer_size_layout_7243,
    __split_buffer_size_layout_76c1, __split_buffer_size_layout_7942, __split_buffer_size_layout_7c22,
    __split_buffer_size_layout_7f58, __split_buffer_size_layout_833f, __split_buffer_size_layout_859b,
    __split_buffer_size_layout_88fd, __split_buffer_size_layout_8913, __split_buffer_size_layout_89d5,
    __split_buffer_size_layout_970a, __split_buffer_size_layout_9c10, __split_buffer_size_layout_a065,
    __split_buffer_size_layout_a5ba, __split_buffer_size_layout_a643, __split_buffer_size_layout_a6f0,
    __split_buffer_size_layout_acea, __split_buffer_size_layout_ae08, __split_buffer_size_layout_aec3,
    __split_buffer_size_layout_affa, __split_buffer_size_layout_b136, __split_buffer_size_layout_b25a,
    __split_buffer_size_layout_b279, __split_buffer_size_layout_b465, __split_buffer_size_layout_b6c5,
    __split_buffer_size_layout_bcc0, __split_buffer_size_layout_bdf2, __split_buffer_size_layout_be65,
    __split_buffer_size_layout_c5dc, __split_buffer_size_layout_c786, __split_buffer_size_layout_c7cd,
    __split_buffer_size_layout_c930, __split_buffer_size_layout_c93e, __split_buffer_size_layout_cb77,
    __split_buffer_size_layout_cc04, __split_buffer_size_layout_cc22, __split_buffer_size_layout_cd98,
    __split_buffer_size_layout_cf28, __split_buffer_size_layout_d011, __split_buffer_size_layout_d05d,
    __split_buffer_size_layout_d331, __split_buffer_size_layout_d37c, __split_buffer_size_layout_e0d3,
    __split_buffer_size_layout_e274, __split_buffer_size_layout_e543, __split_buffer_size_layout_e6d6,
    __split_buffer_size_layout_e71c, __split_buffer_size_layout_e74d, __split_buffer_size_layout_e911,
    __split_buffer_size_layout_ebae, __split_buffer_size_layout_edc7, __split_buffer_size_layout_f398,
    __split_buffer_size_layout_f39a, __split_buffer_size_layout_f8b9, __split_buffer_size_layout_fa19,
    __split_buffer_size_layout_ff35, __split_buffer_string_view_d355, __split_buffer_tuple_string_6d62,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::{
    pair, pair_3bd7, pair_const_string_Value, pair_const_string_const_string, pair_const_u32_string,
    pair_span_const_u8_9d38,
};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Block_allocator_Block_d7422, __Cr___vector_layout_Entry_allocator_Entry_b2dff,
    __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca, __Cr___vector_layout_TestCase_allocator_TestCase_5cd98,
    __Cr___vector_layout_TestCase_allocator_TestCase_64e17, __Cr___vector_layout_TestCase_allocator_TestCase_69eda,
    __Cr___vector_layout_Value_allocator_Value_6e8a4, __Cr___vector_layout_a0653, __Cr___vector_layout_f97a_4f97a,
    __vector_layout_05a5, __vector_layout_080f, __vector_layout_0998, __vector_layout_0a5a, __vector_layout_0a6e,
    __vector_layout_0cd9, __vector_layout_0fc1, __vector_layout_11b1, __vector_layout_12f9, __vector_layout_1455,
    __vector_layout_18be, __vector_layout_1a30, __vector_layout_1b1b, __vector_layout_1d68, __vector_layout_1ff6,
    __vector_layout_22b8, __vector_layout_2a6d, __vector_layout_2f73, __vector_layout_33cf, __vector_layout_3615,
    __vector_layout_3852, __vector_layout_3c0c, __vector_layout_3d20, __vector_layout_3d43, __vector_layout_3d99,
    __vector_layout_3f16, __vector_layout_4002, __vector_layout_4341, __vector_layout_43a6, __vector_layout_4751,
    __vector_layout_49ae, __vector_layout_49bc, __vector_layout_4efa, __vector_layout_4f4e, __vector_layout_52a1,
    __vector_layout_5516, __vector_layout_5672, __vector_layout_57ab, __vector_layout_5826, __vector_layout_5ac8,
    __vector_layout_5dbe, __vector_layout_5f8e, __vector_layout_6127, __vector_layout_6355, __vector_layout_639c,
    __vector_layout_644d, __vector_layout_678f, __vector_layout_6824, __vector_layout_6c29, __vector_layout_6d17,
    __vector_layout_7064, __vector_layout_7250, __vector_layout_7355, __vector_layout_76a9, __vector_layout_774e,
    __vector_layout_8012, __vector_layout_8205, __vector_layout_8528, __vector_layout_8606, __vector_layout_8678,
    __vector_layout_89a4, __vector_layout_8b74, __vector_layout_8bf8, __vector_layout_8cf9, __vector_layout_9015,
    __vector_layout_91fb, __vector_layout_932c, __vector_layout_9532, __vector_layout_9a60, __vector_layout_9be6,
    __vector_layout_9bf1, __vector_layout_9e5d, __vector_layout_ASTNode_allocator_ASTNode,
    __vector_layout_AnyInvocable_fn_92e9, __vector_layout_BreakPoint_allocator_BreakPoint,
    __vector_layout_BreakpointValues_2879, __vector_layout_ConstantOperand_adf6, __vector_layout_CopyableAny_ef50,
    __vector_layout_FieldType_allocator_FieldType, __vector_layout_FilePathAndData_c6a3,
    __vector_layout_Frame_allocator_Frame, __vector_layout_FunctionType_0beb, __vector_layout_Global_Function_29bd,
    __vector_layout_GoldenCase_allocator_GoldenCase, __vector_layout_IRObject_allocator_IRObject,
    __vector_layout_Input_allocator_Input, __vector_layout_Inst_allocator_Inst,
    __vector_layout_JsType_allocator_JsType, __vector_layout_Matcher_Node_ptr_18a0,
    __vector_layout_Matcher_i32_ref_97a0, __vector_layout_Matcher_u16_ref_18e0, __vector_layout_Matcher_u32_ref_c0bf,
    __vector_layout_Matcher_u8_ref_6220, __vector_layout_ModuleGraphSpec_d10f, __vector_layout_Module_allocator_Module,
    __vector_layout_RecursionGroup_f360, __vector_layout_SourceModuleSpec_9c22, __vector_layout_SpaceStatistics_cb4d,
    __vector_layout_Splice_allocator_Splice, __vector_layout_StateTransition_41f1,
    __vector_layout_State_allocator_State, __vector_layout_StructType_allocator_StructType,
    __vector_layout_SubType_allocator_SubType, __vector_layout_TestCaseData_9b6d,
    __vector_layout_TestClass1_allocator_TestClass1, __vector_layout_TorqueMessage_b263,
    __vector_layout_UnrecognizedFlag_d747, __vector_layout_ValType_allocator_ValType,
    __vector_layout_WasmElemSegment_d448, __vector_layout_WasmTag_allocator_WasmTag, __vector_layout_Wrapped_b0e8,
    __vector_layout_a0bf, __vector_layout_a3d8, __vector_layout_a4b5, __vector_layout_a551, __vector_layout_a6ec,
    __vector_layout_ab17, __vector_layout_ad12, __vector_layout_adb2, __vector_layout_afad, __vector_layout_b008,
    __vector_layout_b12d, __vector_layout_b1be, __vector_layout_b27f, __vector_layout_b51d, __vector_layout_b696,
    __vector_layout_b7d3, __vector_layout_b95a, __vector_layout_ba69, __vector_layout_bbaa, __vector_layout_bd9b,
    __vector_layout_be4e, __vector_layout_bf37, __vector_layout_c247, __vector_layout_c39f, __vector_layout_c4cb,
    __vector_layout_d07f, __vector_layout_d141, __vector_layout_d223, __vector_layout_d738, __vector_layout_d855,
    __vector_layout_d879, __vector_layout_d93b, __vector_layout_dc70, __vector_layout_de2b, __vector_layout_e0a2,
    __vector_layout_e2c5, __vector_layout_e58b, __vector_layout_e5cb, __vector_layout_e9a9, __vector_layout_ec0e,
    __vector_layout_ef12, __vector_layout_ef49, __vector_layout_efc6, __vector_layout_f1e1, __vector_layout_f46c,
    __vector_layout_f549, __vector_layout_f54d, __vector_layout_f581, __vector_layout_f623, __vector_layout_f6aa,
    __vector_layout_fa22, __vector_layout_fadb, __vector_layout_faff, __vector_layout_fc1e, __vector_layout_fcff,
    __vector_layout_fdc6, __vector_layout_i32_RecyclingZoneAllocator_i32, __vector_layout_i32_ZoneIntAllocator,
    __vector_layout_i32_allocator_i32, __vector_layout_i8_allocator_i8, __vector_layout_list_CopyableAny_fc8e,
    __vector_layout_list_i32_allocator_list_i32, __vector_layout_map_i32_i32_2a6f,
    __vector_layout_map_string_Value_36c4, __vector_layout_optional_ASTNode_bbc6, __vector_layout_optional_i32_0a83,
    __vector_layout_pair_f64_usize_ad51, __vector_layout_pair_u32_string_dd1e, __vector_layout_path_allocator_path,
    __vector_layout_set_i32_allocator_set_i32, __vector_layout_string_allocator_string,
    __vector_layout_string_view_eb05, __vector_layout_tuple_string_404c, __vector_layout_vector_Module_a9f9,
    __vector_layout_vector_SubType_0da3, __vector_layout_vector_Value_3c1e, __vector_layout_vector_bool_8fdb,
    __vector_layout_vector_string_789a, __vector_layout_vector_u16_allocator_vector_u16,
    __vector_layout_vector_u8_allocator_vector_u8,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Block_04348, __Cr_vector_Block___destroy_vector_2ace4, __Cr_vector_Block_ptr_fe619,
    __Cr_vector_Chunk_9d677, __Cr_vector_Edge_d92ad, __Cr_vector_Entry_53c04,
    __Cr_vector_Entry__ConstructTransaction_116a2, __Cr_vector_Entry___destroy_vector_47bc2,
    __Cr_vector_Isolate_ptr_94e11, __Cr_vector_Node_ptr__ConstructTransaction_ad1d1, __Cr_vector_Node_ptr_d3540,
    __Cr_vector_SharedOperator__ConstructTransaction_5dced, __Cr_vector_SharedOperator__ConstructTransaction_add11,
    __Cr_vector_TestCase_9bb8e, __Cr_vector_TestCase__ConstructTransaction_14ec2,
    __Cr_vector_TestCase__ConstructTransaction_9ce65, __Cr_vector_TestCase__ConstructTransaction_bc7a2,
    __Cr_vector_TestCase__ConstructTransaction_eef75, __Cr_vector_TestCase___destroy_vector_29e7c,
    __Cr_vector_TestCase___destroy_vector_4914d, __Cr_vector_TestCase___destroy_vector_a8df2,
    __Cr_vector_TestCase___destroy_vector_e8d2e, __Cr_vector_TestCase_a292e, __Cr_vector_TestCase_af2b2,
    __Cr_vector_TestCase_dd348, __Cr_vector_Value__ConstructTransaction_84279,
    __Cr_vector_Value___destroy_vector_8f960, __Cr_vector_Value_e452e, __Cr_vector_Value_ee7f6, __Cr_vector_e8887,
    __Cr_vector_shared_ptr_TestInfo_0092b, __Cr_vector_shared_ptr_TestInfo_193a0,
    __Cr_vector_shared_ptr_TestInfo_1a3bf, __Cr_vector_shared_ptr_TestInfo_1d077,
    __Cr_vector_shared_ptr_TestInfo_1d6b5, __Cr_vector_shared_ptr_TestInfo_20c2f,
    __Cr_vector_shared_ptr_TestInfo_2531f, __Cr_vector_shared_ptr_TestInfo_2534f,
    __Cr_vector_shared_ptr_TestInfo_270d1, __Cr_vector_shared_ptr_TestInfo_4264b,
    __Cr_vector_shared_ptr_TestInfo_434f9, __Cr_vector_shared_ptr_TestInfo_4a03c,
    __Cr_vector_shared_ptr_TestInfo_57624, __Cr_vector_shared_ptr_TestInfo_5d743,
    __Cr_vector_shared_ptr_TestInfo_632c0, __Cr_vector_shared_ptr_TestInfo_6d519,
    __Cr_vector_shared_ptr_TestInfo_70ab3, __Cr_vector_shared_ptr_TestInfo_871e8,
    __Cr_vector_shared_ptr_TestInfo_88c5a, __Cr_vector_shared_ptr_TestInfo_9e897,
    __Cr_vector_shared_ptr_TestInfo_a3541, __Cr_vector_shared_ptr_TestInfo_a7ce3,
    __Cr_vector_shared_ptr_TestInfo_b8bd5, __Cr_vector_shared_ptr_TestInfo_c208e,
    __Cr_vector_shared_ptr_TestInfo_cdd26, __Cr_vector_shared_ptr_TestInfo_d5991,
    __Cr_vector_shared_ptr_TestInfo_e28bd, __Cr_vector_shared_ptr_TestInfo_e6c2f,
    __Cr_vector_shared_ptr_TestInfo_eeb68, __Cr_vector_shared_ptr_TestInfo_f3df1,
    __Cr_vector_shared_ptr_TestInfo_f577d, __Cr_vector_shared_ptr_TestInfo_fa185,
    __Cr_vector_shared_ptr_TestInfo_fdbed, vector_0051, vector_0051___destroy_vector, vector_00e3,
    vector_00e3__ConstructTransaction, vector_00e3___destroy_vector, vector_0429, vector_0429__ConstructTransaction,
    vector_0429___destroy_vector, vector_0d6f, vector_0e9d, vector_0e9d__ConstructTransaction,
    vector_0e9d___destroy_vector, vector_1232, vector_1232___destroy_vector, vector_164e,
    vector_164e__ConstructTransaction, vector_164e___destroy_vector, vector_165a__ConstructTransaction, vector_1b15,
    vector_1b15___destroy_vector, vector_1f53, vector_1f53___destroy_vector, vector_1f82,
    vector_2619__ConstructTransaction, vector_27c8, vector_27c8__ConstructTransaction, vector_27c8___destroy_vector,
    vector_2a20, vector_2a20___destroy_vector, vector_2e1d, vector_2e1d__ConstructTransaction,
    vector_2e1d___destroy_vector, vector_304f__ConstructTransaction, vector_3270__ConstructTransaction, vector_358e,
    vector_358e__ConstructTransaction, vector_358e___destroy_vector, vector_3be4, vector_4495,
    vector_4495___destroy_vector, vector_479f__ConstructTransaction, vector_4e46__ConstructTransaction,
    vector_536b__ConstructTransaction, vector_542c, vector_542c__ConstructTransaction, vector_542c___destroy_vector,
    vector_5554, vector_5554__ConstructTransaction, vector_5554___destroy_vector, vector_59b6,
    vector_59b6__ConstructTransaction, vector_59b6___destroy_vector, vector_5a2f, vector_5a2f___destroy_vector,
    vector_646c, vector_6557, vector_6557___destroy_vector, vector_70a6, vector_70a6__ConstructTransaction,
    vector_70a6___destroy_vector, vector_71c5, vector_7325, vector_7325__ConstructTransaction,
    vector_7325___destroy_vector, vector_743c, vector_743c__ConstructTransaction, vector_743c___destroy_vector,
    vector_7609__ConstructTransaction, vector_7d2a__ConstructTransaction, vector_7d3a,
    vector_7d3a__ConstructTransaction, vector_7d3a___destroy_vector, vector_7d62__ConstructTransaction, vector_82ca,
    vector_82ca__ConstructTransaction, vector_82ca___destroy_vector, vector_8556__ConstructTransaction, vector_8754,
    vector_8754___destroy_vector, vector_891e, vector_891e__ConstructTransaction, vector_891e___destroy_vector,
    vector_8c51, vector_8c51__ConstructTransaction, vector_8c51___destroy_vector, vector_8ec1,
    vector_8ec1___destroy_vector, vector_8f3c, vector_934a__ConstructTransaction, vector_957a,
    vector_957a__ConstructTransaction, vector_957a___destroy_vector, vector_9887, vector_9887__ConstructTransaction,
    vector_9887___destroy_vector, vector_9bb9, vector_9bb9__ConstructTransaction, vector_9bb9___destroy_vector,
    vector_9c23, vector_9c23__ConstructTransaction, vector_9c23___destroy_vector, vector_ASTNode,
    vector_ASTNode__ConstructTransaction, vector_ASTNode___destroy_vector, vector_AddOrSub128__ConstructTransaction,
    vector_AllocatedOperand, vector_AllocatedOperand__ConstructTransaction, vector_AnyInvocable_fn,
    vector_ArchShuffle__ConstructTransaction, vector_ArrayType, vector_BinaryOperation__ConstructTransaction,
    vector_BoundedLoop__ConstructTransaction, vector_BoundedPartialLoop__ConstructTransaction, vector_BreakPoint,
    vector_BreakPoint__ConstructTransaction, vector_BreakPoint___destroy_vector, vector_BreakpointValues,
    vector_BreakpointValues__ConstructTransaction, vector_BreakpointValues___destroy_vector,
    vector_Chunk__ConstructTransaction, vector_CompiledWasmModule, vector_ConstantOperand,
    vector_ConstantOperand__ConstructTransaction, vector_CopyableAny, vector_CopyableAny__ConstructTransaction,
    vector_CopyableAny___destroy_vector, vector_CustomSpaceIndex__ConstructTransaction, vector_DebugSideTableEntry,
    vector_DebugSideTableEntry__ConstructTransaction, vector_DebugSideTableEntry___destroy_vector,
    vector_DictionaryEntry_string, vector_DictionaryEntry_string__ConstructTransaction,
    vector_DictionaryEntry_string___destroy_vector, vector_DictionaryEntry_vector_i32,
    vector_DictionaryEntry_vector_i32__ConstructTransaction, vector_DictionaryEntry_vector_u16,
    vector_DictionaryEntry_vector_u16__ConstructTransaction, vector_DictionaryEntry_vector_u8,
    vector_DictionaryEntry_vector_u8__ConstructTransaction, vector_DictionaryEntry_vector_u8___destroy_vector,
    vector_DirectHandleUnchecked_String___ConstructTransaction, vector_DriverActionSpec,
    vector_DriverActionSpec__ConstructTransaction, vector_EdgeSpec, vector_EdgeSpec__ConstructTransaction,
    vector_Edge__ConstructTransaction, vector_ElementAccess__ConstructTransaction, vector_EnvelopeEncoder,
    vector_FieldType, vector_FieldType__ConstructTransaction, vector_FilePathAndData,
    vector_FilePathAndData___destroy_vector, vector_FlagAndName, vector_FlagAndName__ConstructTransaction,
    vector_Flags, vector_Float32, vector_Float32Type__ConstructTransaction, vector_Float64Type__ConstructTransaction,
    vector_Frame, vector_Frame___destroy_vector, vector_FunctionType, vector_FunctionType___destroy_vector,
    vector_FuzzBinopOp, vector_FuzzBinopOp__ConstructTransaction, vector_FuzzExtMulPairwiseTree,
    vector_FuzzExtMulPairwiseTree__ConstructTransaction, vector_GenerationLimit,
    vector_GenerationLimit__ConstructTransaction, vector_Global_Function, vector_Global_Function__ConstructTransaction,
    vector_Global_Function___destroy_vector, vector_Global_Module, vector_GoldenCase,
    vector_GoldenCase___destroy_vector, vector_Handle_FixedArray, vector_Handle_FixedArray__ConstructTransaction,
    vector_Handle_HeapNumber, vector_Handle_JSArray, vector_Handle_JSArray__ConstructTransaction, vector_Handle_Map,
    vector_Handle_String_, vector_Handle_WasmExportedFunction, vector_HeapEntry_ptr__ConstructTransaction,
    vector_IRObject, vector_IRObject__ConstructTransaction, vector_IRObject___destroy_vector, vector_Input,
    vector_Input___destroy_vector, vector_Inst, vector_InstructionOperand,
    vector_InstructionOperand__ConstructTransaction, vector_InternalFieldData_ptr, vector_JsType,
    vector_JsType___destroy_vector, vector_LastEdgeAndCounter, vector_LastEdgeAndCounter__ConstructTransaction,
    vector_LastEdgeAndCounter___destroy_vector, vector_LoadWithToInt64Extension__ConstructTransaction,
    vector_LocalUnchecked_FixedArray__ConstructTransaction, vector_Local_String_,
    vector_Local_String___ConstructTransaction, vector_Location, vector_MachInst2__ConstructTransaction,
    vector_MachineType__ConstructTransaction, vector_Matcher_BasicBlock_ptr_ref, vector_Matcher_Node_ptr,
    vector_Matcher_Node_ptr__ConstructTransaction, vector_Matcher_Node_ptr___destroy_vector,
    vector_Matcher_Node_ptr_ref, vector_Matcher_TryAbortResult_ref, vector_Matcher_i32_ref, vector_Matcher_string_ref,
    vector_Matcher_string_ref___destroy_vector, vector_Matcher_u16_ref, vector_Matcher_u32_ref, vector_Matcher_u8_ref,
    vector_MemoryAccess__ConstructTransaction, vector_MemoryRange, vector_MemoryRange__ConstructTransaction,
    vector_MicrotaskQueueTestConfig, vector_MicrotaskQueueTestConfig__ConstructTransaction, vector_Module,
    vector_ModuleGraphSpec, vector_ModuleGraphSpec___destroy_vector, vector_Module__ConstructTransaction,
    vector_Module___destroy_vector, vector_Nullability, vector_Nullability__ConstructTransaction, vector_NumType,
    vector_NumberFormatSpan__ConstructTransaction, vector_ObjectRequest, vector_ObjectRequest__ConstructTransaction,
    vector_OldLimit, vector_OldLimit__ConstructTransaction, vector_OverflowBinopOp__ConstructTransaction,
    vector_ParkedThread_ptr, vector_PersistentMap_i32_i32, vector_PositionTableEntry,
    vector_PositionTableEntry__ConstructTransaction, vector_Prefilter_ptr, vector_Prefilter_ptr__ConstructTransaction,
    vector_PropertyDetails, vector_PropertyDetails__ConstructTransaction, vector_PureOperator__ConstructTransaction,
    vector_RecursionGroup, vector_RecursionGroup__ConstructTransaction, vector_RecursionGroup___destroy_vector,
    vector_RefType, vector_Regexp_ptr, vector_Regexp_ptr__ConstructTransaction, vector_RuneRange,
    vector_RunningThread_ptr, vector_SegmentBase, vector_Segment_ptr, vector_SharedFlag,
    vector_SharedFlag__ConstructTransaction, vector_ShuffleWithZeroInput__ConstructTransaction, vector_Simd128,
    vector_SnapshotScopeId, vector_SnapshotScopeId__ConstructTransaction, vector_SnapshotSourceScopeData,
    vector_SnapshotSourceScopeData___destroy_vector, vector_SnapshotSourceScopeData_ptr, vector_SourceModuleSpec,
    vector_SourceModuleSpec__ConstructTransaction, vector_SourceModuleSpec___destroy_vector, vector_SpaceStatistics,
    vector_Splice, vector_State, vector_StateTransition, vector_StateTransition__ConstructTransaction,
    vector_StateTransition___destroy_vector, vector_State__ConstructTransaction, vector_State___destroy_vector,
    vector_StmtSpec, vector_StmtSpec__ConstructTransaction, vector_StructType, vector_StructType___destroy_vector,
    vector_SubType, vector_SubType__ConstructTransaction, vector_SubType___destroy_vector,
    vector_SwizzleConstants__ConstructTransaction, vector_Tagged_FixedArray, vector_Tagged_Object,
    vector_Tagged_Object__ConstructTransaction, vector_TestCaseData, vector_TestCaseData__ConstructTransaction,
    vector_TestClass1, vector_TestClass1__ConstructTransaction, vector_TestClass1___destroy_vector,
    vector_ThenExportSpec, vector_ThreadId, vector_ThreadId__ConstructTransaction, vector_TorqueMessage,
    vector_TracedReference_Object, vector_TracedReference_Object__ConstructTransaction,
    vector_TracedReference_Object___destroy_vector, vector_UnrecognizedFlag, vector_UnrecognizedFlag___destroy_vector,
    vector_ValType, vector_ValType__ConstructTransaction, vector_VariableDefinition,
    vector_VariableDefinition___destroy_vector, vector_WasmCodePointer, vector_WasmCodeRange,
    vector_WasmCodeRange__ConstructTransaction, vector_WasmElemSegment, vector_WasmTag,
    vector_WasmValue__ConstructTransaction, vector_Word32Type__ConstructTransaction,
    vector_Word64Type__ConstructTransaction, vector_Wrapped_574a, vector_Wrapped_574a__ConstructTransaction,
    vector_Wrapped_574a___destroy_vector, vector_YoungLimit, vector_YoungLimit__ConstructTransaction, vector_a206,
    vector_a206__ConstructTransaction, vector_a206___destroy_vector, vector_a57f, vector_a57f__ConstructTransaction,
    vector_a57f___destroy_vector, vector_a654__ConstructTransaction, vector_a928__ConstructTransaction,
    vector_array_Simd128_2, vector_array_Simd128_3, vector_array_Simd128_4, vector_array_f32_16,
    vector_array_f32_16__ConstructTransaction, vector_array_f32_8, vector_array_f32_8__ConstructTransaction,
    vector_array_f64_8, vector_array_f64_8__ConstructTransaction, vector_array_i16_16,
    vector_array_i16_16__ConstructTransaction, vector_array_i32_4, vector_array_i32_4__ConstructTransaction,
    vector_array_i8_32, vector_array_i8_32__ConstructTransaction, vector_array_u16_16,
    vector_array_u16_16__ConstructTransaction, vector_array_u8_16, vector_array_u8_16__ConstructTransaction,
    vector_array_u8_32, vector_array_u8_32__ConstructTransaction, vector_array_usize_12,
    vector_array_usize_12__ConstructTransaction, vector_array_usize_4, vector_array_usize_4__ConstructTransaction,
    vector_array_usize_8, vector_array_usize_8__ConstructTransaction, vector_b57b, vector_b57b__ConstructTransaction,
    vector_b57b___destroy_vector, vector_b755, vector_b75c, vector_c082, vector_c082__ConstructTransaction,
    vector_c082___destroy_vector, vector_c4de, vector_c4de___destroy_vector, vector_c9e5,
    vector_const_HeapGraphEdge_ptr, vector_const_Operator_ptr, vector_const_SubType_ptr, vector_const_TestInfo_ptr,
    vector_const_string_ptr, vector_const_void_ptr, vector_d124__ConstructTransaction, vector_d8ff,
    vector_e284__ConstructTransaction, vector_e2f6, vector_e2f6__ConstructTransaction, vector_e2f6___destroy_vector,
    vector_e374__ConstructTransaction, vector_e4cb, vector_e4cb___destroy_vector, vector_e52f__ConstructTransaction,
    vector_e5dc__ConstructTransaction, vector_e6d1, vector_e6d1___destroy_vector, vector_e717,
    vector_e717__ConstructTransaction, vector_e717___destroy_vector, vector_ef34, vector_ef34__ConstructTransaction,
    vector_ef34___destroy_vector, vector_ef39__ConstructTransaction, vector_f5f1, vector_f5f1__ConstructTransaction,
    vector_f5f1___destroy_vector, vector_f70f, vector_f70f__ConstructTransaction, vector_f70f___destroy_vector,
    vector_f8b4, vector_f8b4___destroy_vector, vector_f940, vector_f940___destroy_vector, vector_f974,
    vector_f974__ConstructTransaction, vector_f974___destroy_vector, vector_fd53, vector_fd53__ConstructTransaction,
    vector_fd53___destroy_vector, vector_ff05__ConstructTransaction, vector_i32, vector_i32_RecyclingZoneAllocator_i32,
    vector_i32_RecyclingZoneAllocator_i32__ConstructTransaction,
    vector_i32_RecyclingZoneAllocator_i32___destroy_vector, vector_i32_ZoneIntAllocator,
    vector_i32_ZoneIntAllocator__ConstructTransaction, vector_i32_ZoneIntAllocator___destroy_vector,
    vector_i32__ConstructTransaction, vector_i32___destroy_vector, vector_i8, vector_i8__ConstructTransaction,
    vector_i8___destroy_vector, vector_i8_ptr__ConstructTransaction, vector_list_CopyableAny,
    vector_list_CopyableAny__ConstructTransaction, vector_list_CopyableAny___destroy_vector,
    vector_list_ElementOfImplCorpusType, vector_list_ElementOfImplCorpusType__ConstructTransaction,
    vector_list_ElementOfImplCorpusType___destroy_vector, vector_list_i32, vector_list_i32__ConstructTransaction,
    vector_list_i32___destroy_vector, vector_list_tuple_i8__ConstructTransaction, vector_list_tuple_string_CopyableAny,
    vector_list_tuple_string_CopyableAny__ConstructTransaction, vector_list_tuple_string_CopyableAny___destroy_vector,
    vector_map_i32_i32, vector_map_i32_i32__ConstructTransaction, vector_map_i32_i32___destroy_vector,
    vector_map_string_Value, vector_map_string_Value___destroy_vector, vector_optional_ASTNode,
    vector_optional_ASTNode___destroy_vector, vector_optional_i32, vector_optional_i32__ConstructTransaction,
    vector_optional_i32___destroy_vector, vector_pair_const_UseCounterFeature_i32,
    vector_pair_const_i8_ptr_const_i8_ptr__ConstructTransaction, vector_pair_f64_usize,
    vector_pair_f64_usize__ConstructTransaction, vector_pair_span_const_u8_span_const_u8, vector_pair_string_ByteSize,
    vector_pair_string_ByteSize__ConstructTransaction, vector_pair_string_Value,
    vector_pair_string_Value___destroy_vector, vector_pair_string_string, vector_pair_string_usize,
    vector_pair_string_usize__ConstructTransaction, vector_pair_u32_string, vector_pair_u32_string___destroy_vector,
    vector_pair_usize_i32, vector_pair_vector_i32_vector_i32, vector_pair_vector_i32_vector_i32__ConstructTransaction,
    vector_pair_vector_i32_vector_i32___destroy_vector, vector_path, vector_path__ConstructTransaction,
    vector_path___destroy_vector, vector_set_i32, vector_set_i32___destroy_vector, vector_string,
    vector_string___destroy_vector, vector_string_view, vector_string_view__ConstructTransaction,
    vector_tuple_CopyableAny, vector_tuple_CopyableAny_CopyableAny,
    vector_tuple_CopyableAny_CopyableAny__ConstructTransaction, vector_tuple_CopyableAny_CopyableAny___destroy_vector,
    vector_tuple_CopyableAny__ConstructTransaction, vector_tuple_CopyableAny___destroy_vector,
    vector_tuple_ElementOfImplCorpusType__ConstructTransaction,
    vector_tuple_ElementOfImplCorpusType_u8__ConstructTransaction, vector_tuple_ModuleGraphSpec,
    vector_tuple_ModuleGraphSpec___destroy_vector, vector_tuple_WasmOpcode_Float32,
    vector_tuple_WasmOpcode_Float32_Float32, vector_tuple_array_i32_4__ConstructTransaction,
    vector_tuple_bool__ConstructTransaction, vector_tuple_const_i8_ptr_i32,
    vector_tuple_const_i8_ptr_i32__ConstructTransaction, vector_tuple_f64__ConstructTransaction, vector_tuple_i32,
    vector_tuple_i32__ConstructTransaction, vector_tuple_i32_i32_tuple_i32__ConstructTransaction,
    vector_tuple_i32_i32_vector_u8, vector_tuple_i32_i32_vector_u8__ConstructTransaction,
    vector_tuple_i32_i32_vector_u8___destroy_vector, vector_tuple_i32_i32_vector_u8_bool,
    vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction, vector_tuple_i32_i32_vector_u8_bool___destroy_vector,
    vector_tuple_i8__ConstructTransaction, vector_tuple_list_CopyableAny,
    vector_tuple_list_CopyableAny__ConstructTransaction, vector_tuple_list_CopyableAny___destroy_vector,
    vector_tuple_list_i32_list_i32, vector_tuple_list_i32_list_i32__ConstructTransaction,
    vector_tuple_list_i32_list_i32___destroy_vector, vector_tuple_set_i32_set_i32,
    vector_tuple_set_i32_set_i32___destroy_vector, vector_tuple_string, vector_tuple_string_CopyableAny,
    vector_tuple_string_CopyableAny__ConstructTransaction, vector_tuple_string_CopyableAny___destroy_vector,
    vector_tuple_string_Flags_vector_u16, vector_tuple_string_Flags_vector_u16___destroy_vector,
    vector_tuple_string_Flags_vector_u8, vector_tuple_string_Flags_vector_u8___destroy_vector,
    vector_tuple_string__ConstructTransaction, vector_tuple_string___destroy_vector, vector_tuple_string_string,
    vector_tuple_string_string__ConstructTransaction, vector_tuple_string_string___destroy_vector,
    vector_tuple_tuple_CopyableAny, vector_tuple_tuple_CopyableAny__ConstructTransaction,
    vector_tuple_tuple_CopyableAny___destroy_vector, vector_tuple_u32__ConstructTransaction,
    vector_tuple_u8_ElementOfImplCorpusType__ConstructTransaction,
    vector_tuple_variant_Flag_Flag__ConstructTransaction, vector_tuple_vector_Module,
    vector_tuple_vector_Module___destroy_vector, vector_tuple_vector_i32_i32,
    vector_tuple_vector_i32_i32__ConstructTransaction, vector_tuple_vector_i32_i32___destroy_vector, vector_u16,
    vector_unique_ptr_CachedData, vector_unique_ptr_CachedData___destroy_vector,
    vector_unique_ptr_ConsumeCodeCacheTask, vector_unique_ptr_ConsumeCodeCacheTask___destroy_vector,
    vector_unique_ptr_CustomSpaceBase, vector_unique_ptr_DeserializeThread,
    vector_unique_ptr_DeserializeThread___destroy_vector, vector_unique_ptr_InfiniteLooperThread,
    vector_unique_ptr_InfiniteLooperThread___destroy_vector, vector_unique_ptr_MergeThread,
    vector_unique_ptr_MergeThread___destroy_vector, vector_unique_ptr_MutexTestThread,
    vector_unique_ptr_MutexTestThread__ConstructTransaction, vector_unique_ptr_MutexTestThread___destroy_vector,
    vector_unique_ptr_u32, vector_unique_ptr_u8_array, vector_usize_StrongRootAllocator_usize__ConstructTransaction,
    vector_usize_StrongRootAllocator_usize___destroy_vector, vector_variant_Flag_Flag__ConstructTransaction,
    vector_variant_GenericKind_u32, vector_variant_NumType_RefType, vector_vector_DriverActionSpec,
    vector_vector_EdgeSpec, vector_vector_Edge__ConstructTransaction, vector_vector_FieldType,
    vector_vector_FuzzBinopOp, vector_vector_LastEdgeAndCounter,
    vector_vector_LastEdgeAndCounter__ConstructTransaction, vector_vector_Module,
    vector_vector_Module___destroy_vector, vector_vector_RecursionGroup, vector_vector_RecursionGroup___destroy_vector,
    vector_vector_SourceModuleSpec, vector_vector_SourceModuleSpec___destroy_vector, vector_vector_StmtSpec,
    vector_vector_SubType, vector_vector_SubType___destroy_vector, vector_vector_ValType, vector_vector_Value,
    vector_vector_Value___destroy_vector, vector_vector_bool, vector_vector_bool__ConstructTransaction,
    vector_vector_bool___destroy_vector, vector_vector_i32__ConstructTransaction, vector_vector_string,
    vector_vector_string__ConstructTransaction, vector_vector_string___destroy_vector, vector_vector_u16,
    vector_vector_u8, vector_void_ptr,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_vector_i32_vector_i32};
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_i32,
    list_tuple_string_CopyableAny,
};
use crate::lib::map::{map_i32_i32, map_string_Value};
use crate::lib::set::set_i32;
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018, tuple_8356, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag,
    tuple_WasmOpcode_ca5a, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01, tuple_d5eb, tuple_d73d, tuple_fff1,
    tuple_i32_TestCaseData, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32,
    tuple_set_i32_set_i32, tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_string, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b,
    variant_d3fa, variant_e1d0,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::ConstantOperand;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_e402;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::wasm::value_type::{IndependentHeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::{
    AddressType, WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmTag,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__algorithm::copy::__copy_d04e;
use crate::test_::unittests::copies::lib::__algorithm::copy_n::{
    __copy_n_47c3, __copy_n_7b1a, __copy_n_93af, __copy_n_cd0a, __copy_n_def5,
};
use crate::test_::unittests::copies::lib::__algorithm::move_::move__ASTNode_ptr_ASTNode_ptr;
use crate::test_::unittests::copies::lib::__algorithm::move_backward::{
    move_backward_4efd, move_backward_6788, move_backward_6a4a, move_backward_CopyableAny_ptr_CopyableAny_ptr,
    move_backward_Module_ptr_Module_ptr, move_backward_SubType_ptr_SubType_ptr, move_backward_Value_ptr_Value_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::distance::distance_Iterator_;
use crate::test_::unittests::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_5384, __allocate_at_least_ZoneIntAllocator_cccf,
};
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_0126, __uninitialized_allocator_copy_012a, __uninitialized_allocator_copy_0a47,
    __uninitialized_allocator_copy_0b99, __uninitialized_allocator_copy_0c96, __uninitialized_allocator_copy_0d76,
    __uninitialized_allocator_copy_0e16, __uninitialized_allocator_copy_10cf, __uninitialized_allocator_copy_13f2,
    __uninitialized_allocator_copy_160f, __uninitialized_allocator_copy_1697, __uninitialized_allocator_copy_1cf1,
    __uninitialized_allocator_copy_2036, __uninitialized_allocator_copy_2378, __uninitialized_allocator_copy_25b8,
    __uninitialized_allocator_copy_25bf, __uninitialized_allocator_copy_2759, __uninitialized_allocator_copy_2b64,
    __uninitialized_allocator_copy_2d7d, __uninitialized_allocator_copy_3124, __uninitialized_allocator_copy_3e8d,
    __uninitialized_allocator_copy_3e96, __uninitialized_allocator_copy_4466, __uninitialized_allocator_copy_48ec,
    __uninitialized_allocator_copy_4f41, __uninitialized_allocator_copy_514b, __uninitialized_allocator_copy_5222,
    __uninitialized_allocator_copy_53ec, __uninitialized_allocator_copy_5425, __uninitialized_allocator_copy_6166,
    __uninitialized_allocator_copy_6433, __uninitialized_allocator_copy_6537, __uninitialized_allocator_copy_67f7,
    __uninitialized_allocator_copy_6923, __uninitialized_allocator_copy_6b51, __uninitialized_allocator_copy_6b53,
    __uninitialized_allocator_copy_6d2c, __uninitialized_allocator_copy_7539, __uninitialized_allocator_copy_7670,
    __uninitialized_allocator_copy_7c42, __uninitialized_allocator_copy_824a, __uninitialized_allocator_copy_8843,
    __uninitialized_allocator_copy_8949, __uninitialized_allocator_copy_8d8e, __uninitialized_allocator_copy_8f49,
    __uninitialized_allocator_copy_9420, __uninitialized_allocator_copy_9e25, __uninitialized_allocator_copy_a114,
    __uninitialized_allocator_copy_allocator_State_e853, __uninitialized_allocator_copy_allocator_Value_a8a2,
    __uninitialized_allocator_copy_allocator_i32_852a, __uninitialized_allocator_copy_allocator_i32_9b69,
    __uninitialized_allocator_copy_allocator_i8_570f, __uninitialized_allocator_copy_allocator_path_3898,
    __uninitialized_allocator_copy_b663, __uninitialized_allocator_copy_bf0f, __uninitialized_allocator_copy_c043,
    __uninitialized_allocator_copy_c2d9, __uninitialized_allocator_copy_c5ff, __uninitialized_allocator_copy_c818,
    __uninitialized_allocator_copy_ced1, __uninitialized_allocator_copy_d5bf, __uninitialized_allocator_copy_d8a9,
    __uninitialized_allocator_copy_da44, __uninitialized_allocator_copy_dea6, __uninitialized_allocator_copy_e004,
    __uninitialized_allocator_copy_e5c6, __uninitialized_allocator_copy_ea13, __uninitialized_allocator_copy_ebc5,
    __uninitialized_allocator_copy_ed09, __uninitialized_allocator_copy_ee90, __uninitialized_allocator_copy_f081,
    __uninitialized_allocator_copy_f124, __uninitialized_allocator_copy_f9c5, __uninitialized_allocator_copy_fbb3,
};
use crate::test_::unittests::copies::lib::__vector::layout::__vector_layout_35c1;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    FieldType, FunctionType, Module, RecursionGroup, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2a54_iterator, raw_hash_set_939e_iterator, raw_hash_set_FlatHashSetPolicy_u32_iterator,
    raw_hash_set_FlatHashSetPolicy_u8_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_TestInfo;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl rt::Destroy for vector_GenerationLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_GenerationLimit) { vector_GenerationLimit::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Value_e452e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Value_e452e) { __Cr_vector_Value_e452e::__Cr_dtor_7b13c(this) }
}

impl rt::Destroy for vector_LastEdgeAndCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LastEdgeAndCounter) { vector_LastEdgeAndCounter::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_OldLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_OldLimit) { vector_OldLimit::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_TestCase_af2b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase_af2b2) { __Cr_vector_TestCase_af2b2::__Cr_dtor_d6c0c(this) }
}

impl rt::Destroy for __Cr_vector_TestCase_dd348 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase_dd348) { __Cr_vector_TestCase_dd348::__Cr_dtor_51384(this) }
}

impl rt::Destroy for __Cr_vector_TestCase_a292e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase_a292e) { __Cr_vector_TestCase_a292e::__Cr_dtor_f51cd(this) }
}

impl rt::Destroy for __Cr_vector_TestCase_9bb8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase_9bb8e) { __Cr_vector_TestCase_9bb8e::__Cr_dtor_e1145(this) }
}

impl rt::Destroy for vector_Wrapped_574a {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Wrapped_574a) { vector_Wrapped_574a::__Cr_dtor_c2247(this) }
}

impl rt::Destroy for vector_YoungLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_YoungLimit) { vector_YoungLimit::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_UnrecognizedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_UnrecognizedFlag) { vector_UnrecognizedFlag::__Cr_dtor_f9d21(this) }
}

impl rt::Destroy for vector_const_string_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_string_ptr) { vector_const_string_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_TestInfo_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_TestInfo_ptr) { vector_const_TestInfo_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_HeapGraphEdge_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_HeapGraphEdge_ptr) {
        vector_const_HeapGraphEdge_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_const_Operator_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Operator_ptr) { vector_const_Operator_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_SubType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_SubType_ptr) { vector_const_SubType_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_const_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_void_ptr) { vector_const_void_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Block_04348 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Block_04348) { __Cr_vector_Block_04348::__Cr_dtor_ea549(this) }
}

impl rt::Destroy for vector_2e1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2e1d) { vector_2e1d::__Cr_dtor_23365(this) }
}

impl rt::Destroy for vector_9c23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_9c23) { vector_9c23::__Cr_dtor_cbb88(this) }
}

impl rt::Destroy for vector_646c {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_646c) { vector_646c::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_f5f1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f5f1) { vector_f5f1::__Cr_dtor_8de0b(this) }
}

impl rt::Destroy for vector_00e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_00e3) { vector_00e3::__Cr_dtor_73e59(this) }
}

impl rt::Destroy for vector_f70f {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f70f) { vector_f70f::__Cr_dtor_8de0b(this) }
}

impl rt::Destroy for vector_8f3c {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8f3c) { vector_8f3c::__Cr_dtor_8de0b(this) }
}

impl rt::Destroy for vector_f974 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f974) { vector_f974::__Cr_dtor_8de0b(this) }
}

impl rt::Destroy for vector_c9e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c9e5) { vector_c9e5::__Cr_dtor_8de0b(this) }
}

impl rt::Destroy for vector_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CopyableAny) { vector_CopyableAny::__Cr_dtor_cd636(this) }
}

impl rt::Destroy for vector_DictionaryEntry_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_string) { vector_DictionaryEntry_string::__Cr_dtor_19ebe(this) }
}

impl rt::Destroy for vector_DictionaryEntry_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_i32) {
        vector_DictionaryEntry_vector_i32::__Cr_dtor_2ce33(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_u8) {
        vector_DictionaryEntry_vector_u8::__Cr_dtor_2ce33(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_u16) {
        vector_DictionaryEntry_vector_u16::__Cr_dtor_2ce33(this)
    }
}

impl rt::Destroy for vector_FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FilePathAndData) { vector_FilePathAndData::__Cr_dtor_223f6(this) }
}

impl rt::Destroy for vector_Input {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Input) { vector_Input::__Cr_dtor_b41c1(this) }
}

impl rt::Destroy for __Cr_vector_Edge_d92ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Edge_d92ad) { __Cr_vector_Edge_d92ad::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ASTNode) { vector_ASTNode::__Cr_dtor_630ca(this) }
}

impl rt::Destroy for vector_i32_RecyclingZoneAllocator_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32_RecyclingZoneAllocator_i32) {
        vector_i32_RecyclingZoneAllocator_i32::__Cr_dtor_e1c9b(this)
    }
}

impl rt::Destroy for vector_i32_ZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32_ZoneIntAllocator) { vector_i32_ZoneIntAllocator::__Cr_dtor_81b54(this) }
}

impl rt::Destroy for vector_Frame {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Frame) { vector_Frame::__Cr_dtor_30b72(this) }
}

impl rt::Destroy for vector_Prefilter_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Prefilter_ptr) { vector_Prefilter_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Inst {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Inst) { vector_Inst::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Regexp_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Regexp_ptr) { vector_Regexp_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_RuneRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RuneRange) { vector_RuneRange::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_f64_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f64_8) { vector_array_f64_8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_f32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f32_16) { vector_array_f32_16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_f32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f32_8) { vector_array_f32_8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i32_4) { vector_array_i32_4::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_i16_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i16_16) { vector_array_i16_16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_i8_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i8_32) { vector_array_i8_32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u8_16) { vector_array_u8_16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_u8_32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u8_32) { vector_array_u8_32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_usize_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_12) { vector_array_usize_12::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_usize_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_4) { vector_array_usize_4::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_usize_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_8) { vector_array_usize_8::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_u16_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u16_16) { vector_array_u16_16::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_Simd128_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_Simd128_2) { vector_array_Simd128_2::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_Simd128_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_Simd128_3) { vector_array_Simd128_3::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_array_Simd128_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_Simd128_4) { vector_array_Simd128_4::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_map_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_map_i32_i32) { vector_map_i32_i32::__Cr_dtor_89f12(this) }
}

impl rt::Destroy for vector_map_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_map_string_Value) { vector_map_string_Value::__Cr_dtor_a5bfa(this) }
}

impl rt::Destroy for vector_optional_ASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_optional_ASTNode) { vector_optional_ASTNode::__Cr_dtor_3ec58(this) }
}

impl rt::Destroy for vector_optional_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_optional_i32) { vector_optional_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_f64_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_f64_usize) { vector_pair_f64_usize::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_pair_span_const_u8_span_const_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_span_const_u8_span_const_u8) {
        vector_pair_span_const_u8_span_const_u8::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_4495 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4495) { vector_4495::__Cr_dtor_1a42f(this) }
}

impl rt::Destroy for vector_pair_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_Value) { vector_pair_string_Value::__Cr_dtor_958d2(this) }
}

impl rt::Destroy for vector_pair_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_usize) { vector_pair_string_usize::__Cr_dtor_b8547(this) }
}

impl rt::Destroy for vector_pair_string_ByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_ByteSize) { vector_pair_string_ByteSize::__Cr_dtor_b8547(this) }
}

impl rt::Destroy for vector_pair_vector_i32_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_vector_i32_vector_i32) {
        vector_pair_vector_i32_vector_i32::__Cr_dtor_875d6(this)
    }
}

impl rt::Destroy for vector_542c {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_542c) { vector_542c::__Cr_dtor_23593(this) }
}

impl rt::Destroy for vector_pair_usize_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_usize_i32) { vector_pair_usize_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_set_i32) { vector_set_i32::__Cr_dtor_84a83(this) }
}

impl rt::Destroy for vector_tuple_const_i8_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_const_i8_ptr_i32) { vector_tuple_const_i8_ptr_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_tuple_i32_i32_vector_u8_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32_i32_vector_u8_bool) {
        vector_tuple_i32_i32_vector_u8_bool::__Cr_dtor_4e92a(this)
    }
}

impl rt::Destroy for vector_tuple_i32_i32_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32_i32_vector_u8) {
        vector_tuple_i32_i32_vector_u8::__Cr_dtor_dbeb9(this)
    }
}

impl rt::Destroy for vector_tuple_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32) { vector_tuple_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_3be4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3be4) { vector_3be4::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_tuple_set_i32_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_set_i32_set_i32) { vector_tuple_set_i32_set_i32::__Cr_dtor_24abf(this) }
}

impl rt::Destroy for vector_tuple_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string_string) { vector_tuple_string_string::__Cr_dtor_8e0ed(this) }
}

impl rt::Destroy for vector_tuple_string_Flags_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string_Flags_vector_u8) {
        vector_tuple_string_Flags_vector_u8::__Cr_dtor_2dc7f(this)
    }
}

impl rt::Destroy for vector_tuple_string_Flags_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string_Flags_vector_u16) {
        vector_tuple_string_Flags_vector_u16::__Cr_dtor_7f7a1(this)
    }
}

impl rt::Destroy for vector_tuple_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string) { vector_tuple_string::__Cr_dtor_7f5bb(this) }
}

impl rt::Destroy for vector_tuple_vector_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_vector_i32_i32) { vector_tuple_vector_i32_i32::__Cr_dtor_6eda6(this) }
}

impl rt::Destroy for vector_tuple_vector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_vector_Module) { vector_tuple_vector_Module::__Cr_dtor_6d131(this) }
}

impl rt::Destroy for vector_tuple_ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_ModuleGraphSpec) { vector_tuple_ModuleGraphSpec::__Cr_dtor_e0d43(this) }
}

impl rt::Destroy for vector_d8ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_d8ff) { vector_d8ff::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_tuple_WasmOpcode_Float32_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_WasmOpcode_Float32_Float32) {
        vector_tuple_WasmOpcode_Float32_Float32::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_tuple_WasmOpcode_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_WasmOpcode_Float32) {
        vector_tuple_WasmOpcode_Float32::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_5a2f {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_5a2f) { vector_5a2f::__Cr_dtor_b31c2(this) }
}

impl rt::Destroy for vector_71c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_71c5) { vector_71c5::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_b755 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_b755) { vector_b755::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_unique_ptr_MutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_MutexTestThread) {
        vector_unique_ptr_MutexTestThread::__Cr_dtor_f09c4(this)
    }
}

impl rt::Destroy for vector_unique_ptr_u8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_u8_array) { vector_unique_ptr_u8_array::__Cr_dtor_34f7f(this) }
}

impl rt::Destroy for vector_unique_ptr_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_u32) { vector_unique_ptr_u32::__Cr_dtor_35863(this) }
}

impl rt::Destroy for vector_unique_ptr_DeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_DeserializeThread) {
        vector_unique_ptr_DeserializeThread::__Cr_dtor_89a7d(this)
    }
}

impl rt::Destroy for vector_unique_ptr_MergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_MergeThread) { vector_unique_ptr_MergeThread::__Cr_dtor_ee8bd(this) }
}

impl rt::Destroy for vector_unique_ptr_CachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_CachedData) { vector_unique_ptr_CachedData::__Cr_dtor_3e913(this) }
}

impl rt::Destroy for vector_unique_ptr_ConsumeCodeCacheTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ConsumeCodeCacheTask) {
        vector_unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_123b2(this)
    }
}

impl rt::Destroy for vector_e4cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e4cb) { vector_e4cb::__Cr_dtor_6073e(this) }
}

impl rt::Destroy for vector_1b15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1b15) { vector_1b15::__Cr_dtor_543db(this) }
}

impl rt::Destroy for vector_unique_ptr_InfiniteLooperThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_InfiniteLooperThread) {
        vector_unique_ptr_InfiniteLooperThread::__Cr_dtor_3267e(this)
    }
}

impl rt::Destroy for vector_0051 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_0051) { vector_0051::__Cr_dtor_c37e0(this) }
}

impl rt::Destroy for vector_8754 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8754) { vector_8754::__Cr_dtor_234e1(this) }
}

impl rt::Destroy for vector_f940 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f940) { vector_f940::__Cr_dtor_c56e4(this) }
}

impl rt::Destroy for vector_e6d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e6d1) { vector_e6d1::__Cr_dtor_8ca08(this) }
}

impl rt::Destroy for vector_c4de {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c4de) { vector_c4de::__Cr_dtor_1bd53(this) }
}

impl rt::Destroy for vector_1232 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1232) { vector_1232::__Cr_dtor_865b8(this) }
}

impl rt::Destroy for vector_f8b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f8b4) { vector_f8b4::__Cr_dtor_358d4(this) }
}

impl rt::Destroy for vector_1f53 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1f53) { vector_1f53::__Cr_dtor_85c47(this) }
}

impl rt::Destroy for vector_8ec1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8ec1) { vector_8ec1::__Cr_dtor_b2097(this) }
}

impl rt::Destroy for vector_2a20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2a20) { vector_2a20::__Cr_dtor_defb2(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_a416 {
    pub __layout_: __vector_layout_35c1,
}

impl rt::Destroy for vector_variant_GenericKind_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_GenericKind_u32) {
        vector_variant_GenericKind_u32::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_6557 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_6557) { vector_6557::__Cr_dtor_e4f21(this) }
}

impl rt::Destroy for vector_variant_NumType_RefType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_NumType_RefType) {
        vector_variant_NumType_RefType::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_vector_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Value) { vector_vector_Value::__Cr_dtor_95143(this) }
}

impl rt::Destroy for vector_vector_LastEdgeAndCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_LastEdgeAndCounter) {
        vector_vector_LastEdgeAndCounter::__Cr_dtor_ac359(this)
    }
}

impl rt::Destroy for vector_vector_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_bool) { vector_vector_bool::__Cr_dtor_c9d78(this) }
}

impl rt::Destroy for vector_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_u8) { vector_vector_u8::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_DriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_DriverActionSpec) {
        vector_vector_DriverActionSpec::__Cr_dtor_ac359(this)
    }
}

impl rt::Destroy for vector_vector_EdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_EdgeSpec) { vector_vector_EdgeSpec::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_SourceModuleSpec) {
        vector_vector_SourceModuleSpec::__Cr_dtor_61a70(this)
    }
}

impl rt::Destroy for vector_vector_StmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_StmtSpec) { vector_vector_StmtSpec::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_FuzzBinopOp) { vector_vector_FuzzBinopOp::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_FieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_FieldType) { vector_vector_FieldType::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_vector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Module) { vector_vector_Module::__Cr_dtor_12199(this) }
}

impl rt::Destroy for vector_vector_RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_RecursionGroup) { vector_vector_RecursionGroup::__Cr_dtor_a21e6(this) }
}

impl rt::Destroy for vector_vector_SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_SubType) { vector_vector_SubType::__Cr_dtor_70824(this) }
}

impl rt::Destroy for vector_vector_ValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_ValType) { vector_vector_ValType::__Cr_dtor_ac359(this) }
}

impl rt::Destroy for vector_Matcher_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_i32_ref) { vector_Matcher_i32_ref::__Cr_dtor_d7bd3::<*const i32>(this) }
}

impl rt::Destroy for vector_Matcher_string_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_string_ref) { vector_Matcher_string_ref::__Cr_dtor_f8a6f(this) }
}

impl rt::Destroy for vector_Matcher_u8_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_u8_ref) { vector_Matcher_u8_ref::__Cr_dtor_d7bd3::<*const u8>(this) }
}

impl rt::Destroy for vector_Matcher_u32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_u32_ref) { vector_Matcher_u32_ref::__Cr_dtor_d7bd3::<*const u32>(this) }
}

impl rt::Destroy for vector_Matcher_TryAbortResult_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_TryAbortResult_ref) {
        vector_Matcher_TryAbortResult_ref::__Cr_dtor_d7bd3::<*const TryAbortResult>(this)
    }
}

impl rt::Destroy for vector_Matcher_BasicBlock_ptr_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_BasicBlock_ptr_ref) {
        vector_Matcher_BasicBlock_ptr_ref::__Cr_dtor_d7bd3::<*const *mut BasicBlock>(this)
    }
}

impl rt::Destroy for vector_Matcher_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_Node_ptr) {
        vector_Matcher_Node_ptr::__Cr_dtor_d7bd3::<*mut Node>(this)
    }
}

impl rt::Destroy for vector_Matcher_Node_ptr_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_Node_ptr_ref) {
        vector_Matcher_Node_ptr_ref::__Cr_dtor_d7bd3::<*const *mut Node>(this)
    }
}

impl rt::Destroy for __Cr_vector_e8887<usize, StrongRootAllocator_usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_e8887<usize, StrongRootAllocator_usize>) {
        __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::__Cr_dtor_4674e(this)
    }
}

impl rt::Destroy for vector_DriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DriverActionSpec) { vector_DriverActionSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_EdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EdgeSpec) { vector_EdgeSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ModuleGraphSpec) { vector_ModuleGraphSpec::__Cr_dtor_b5a98(this) }
}

impl rt::Destroy for vector_SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourceModuleSpec) { vector_SourceModuleSpec::__Cr_dtor_7d18b(this) }
}

impl rt::Destroy for vector_StmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StmtSpec) { vector_StmtSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ThenExportSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ThenExportSpec) { vector_ThenExportSpec::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_CompiledWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CompiledWasmModule) { vector_CompiledWasmModule::__Cr_dtor_710da(this) }
}

impl rt::Destroy for vector_Global_Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Function) { vector_Global_Function::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for vector_Global_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Module) { vector_Global_Module::__Cr_dtor_797b5(this) }
}

impl rt::Destroy for __Cr_vector_Isolate_ptr_94e11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Isolate_ptr_94e11) { __Cr_vector_Isolate_ptr_94e11::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Local_String_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Local_String_) { vector_Local_String_::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_MemoryRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MemoryRange) { vector_MemoryRange::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Chunk_9d677 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Chunk_9d677) { __Cr_vector_Chunk_9d677::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_TracedReference_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TracedReference_Object) { vector_TracedReference_Object::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Flags) { vector_Flags::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedFlag) { vector_SharedFlag::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ThreadId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ThreadId) { vector_ThreadId::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_TestClass1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestClass1) { vector_TestClass1::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Location {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Location) { vector_Location::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ObjectRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ObjectRequest) { vector_ObjectRequest::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SnapshotScopeId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SnapshotScopeId) { vector_SnapshotScopeId::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SnapshotSourceScopeData_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SnapshotSourceScopeData_ptr) {
        vector_SnapshotSourceScopeData_ptr::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_SnapshotSourceScopeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SnapshotSourceScopeData) {
        vector_SnapshotSourceScopeData::__Cr_dtor_2a7d9(this)
    }
}

impl rt::Destroy for vector_FlagAndName {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FlagAndName) { vector_FlagAndName::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Float32) { vector_Float32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_FixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_FixedArray) { vector_Handle_FixedArray::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_HeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_HeapNumber) { vector_Handle_HeapNumber::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_JSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSArray) { vector_Handle_JSArray::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_Map {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_Map) { vector_Handle_Map::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_String_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_String_) { vector_Handle_String_::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Handle_WasmExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_WasmExportedFunction) {
        vector_Handle_WasmExportedFunction::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_MicrotaskQueueTestConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MicrotaskQueueTestConfig) {
        vector_MicrotaskQueueTestConfig::__Cr_dtor_6810b(this)
    }
}

impl rt::Destroy for vector_ParkedThread_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ParkedThread_ptr) { vector_ParkedThread_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PositionTableEntry) { vector_PositionTableEntry::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PropertyDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PropertyDetails) { vector_PropertyDetails::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_RunningThread_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RunningThread_ptr) { vector_RunningThread_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Segment_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Segment_ptr) { vector_Segment_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_SegmentBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SegmentBase) { vector_SegmentBase::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Simd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Simd128) { vector_Simd128::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Tagged_FixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_FixedArray) { vector_Tagged_FixedArray::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Tagged_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_Object) { vector_Tagged_Object::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmCodePointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCodePointer) { vector_WasmCodePointer::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_AllocatedOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AllocatedOperand) { vector_AllocatedOperand::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ConstantOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ConstantOperand) { vector_ConstantOperand::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_InstructionOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_InstructionOperand) { vector_InstructionOperand::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_PersistentMap_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PersistentMap_i32_i32) { vector_PersistentMap_i32_i32::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Block_ptr_fe619 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Block_ptr_fe619) { __Cr_vector_Block_ptr_fe619::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for __Cr_vector_Node_ptr_d3540 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr_d3540) { __Cr_vector_Node_ptr_d3540::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_InternalFieldData_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_InternalFieldData_ptr) { vector_InternalFieldData_ptr::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_DebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DebugSideTableEntry) { vector_DebugSideTableEntry::__Cr_dtor_c64ec(this) }
}

impl rt::Destroy for vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FuzzBinopOp) { vector_FuzzBinopOp::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_FuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FuzzExtMulPairwiseTree) { vector_FuzzExtMulPairwiseTree::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_Nullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Nullability) { vector_Nullability::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_WasmCodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCodeRange) { vector_WasmCodeRange::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_ArrayType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ArrayType) { vector_ArrayType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_FieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FieldType) { vector_FieldType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_FunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FunctionType) { vector_FunctionType::__Cr_dtor_a0e1c(this) }
}

impl rt::Destroy for vector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Module) { vector_Module::__Cr_dtor_b6134(this) }
}

impl rt::Destroy for vector_NumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NumType) { vector_NumType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_RecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RecursionGroup) { vector_RecursionGroup::__Cr_dtor_94404(this) }
}

impl rt::Destroy for vector_RefType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RefType) { vector_RefType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StructType) { vector_StructType::__Cr_dtor_23bb9(this) }
}

impl rt::Destroy for vector_SubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SubType) { vector_SubType::__Cr_dtor_52a82(this) }
}

impl rt::Destroy for vector_ValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ValType) { vector_ValType::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_EnvelopeEncoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EnvelopeEncoder) { vector_EnvelopeEncoder::__Cr_dtor_6810b(this) }
}

impl rt::Destroy for vector_void_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_void_ptr) { vector_void_ptr::__Cr_dtor_6810b(this) }
}

impl vector_a416 {
    ///
    /// [vector.cons], construct/copy/destroy
    ///
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_35c1::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_a416___destroy_vector::call(&mut vector_a416___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_35c1::new_allocator_1975_ref(
            allocator_traits::<allocator<variant_37e9>>::select_on_container_copy_construction(
                *__vector_layout_35c1::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_65bc(
            this,
            __vector_layout_35c1::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_35c1::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    ///
    /// [vector.capacity], capacity
    ///
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_35c1::__size(&raw const (*this).__layout_) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_35c1::__capacity(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_35c1::__empty(&raw const (*this).__layout_) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<allocator<variant_37e9>>::max_size::<allocator<variant_37e9>, variant_37e9>(
            *__vector_layout_35c1::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }

    ///
    /// element access
    ///
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut variant_37e9 {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_35c1::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut variant_37e9) { Self::emplace_back_7a70(this, __x); }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end(this, __vector_layout_35c1::__begin_ptr(&raw mut (*this).__layout_));
    }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  begin() == nullptr
    ///  Precondition:  size() == 0
    ///  Precondition:  capacity() == 0
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<variant_37e9>(
            __vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_35c1::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size_65bc(
        this: *mut Self,
        __first: *const variant_37e9,
        __last: *const variant_37e9,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_a416___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_a416___destroy_vector>(
            &raw mut guard,
            vector_a416___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_f31e(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_a416___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut variant_37e9) {
        let mut soon_to_be_end = __vector_layout_35c1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_37e9>>::destroy_variant_37e9_ptr(
                *__vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_35c1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __construct_at_end_f31e(
        this: *mut Self,
        __first: *const variant_37e9,
        __last: *const variant_37e9,
        __n: usize,
    ) {
        let mut tx = vector_a416__ConstructTransaction::new(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6923(
            __vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn new_vector_a416_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_35c1::new___vector_layout_35c1_ref(&raw mut (*__x).__layout_) }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_37e9>);
            __Cr___split_buffer_03b59::<variant_37e9>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_35c1::__relocate(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_c778(this: *mut Self, __args: *mut variant_37e9) -> *mut variant_37e9 {
        rt::local!(v, __Cr___split_buffer_03b59<variant_37e9>);
        __Cr___split_buffer_03b59::<variant_37e9>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6c02::end(v as *mut __split_buffer_size_layout_6c02);
        allocator_traits::<allocator<variant_37e9>>::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_579bd(
            *__vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6c02::__set_sentinel(v as *mut __split_buffer_size_layout_6c02, end);
        __vector_layout_35c1::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_7a70(this: *mut Self, __args: *mut variant_37e9) -> *mut variant_37e9 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_37e9>>::__Cr_construct_T_variant_37e9_ptr_variant_37e9_ref_361_579bd(
                *__vector_layout_35c1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_35c1::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_35c1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_c778(this, __args);
        }
        __vector_layout_35c1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_fe090(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_a3d8::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_LastEdgeAndCounter___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_LastEdgeAndCounter___destroy_vector>(
            &raw mut guard,
            vector_LastEdgeAndCounter___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_88c8f(this, __n);
        }
        __exception_guard_noexceptions::<vector_LastEdgeAndCounter___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_88c8f(this: *mut Self, __n: usize) {
        let mut tx = vector_LastEdgeAndCounter__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter != new_end {
            allocator_traits::<allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>>::construct_LastEdgeAndCounter_0(*__vector_layout_a3d8::__alloc(&raw mut (*this).__layout_), pos);
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_2e1d {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_04862(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_ec0e::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_2e1d___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_2e1d___destroy_vector>(
            &raw mut guard,
            vector_2e1d___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_a0870(this, __n);
        }
        __exception_guard_noexceptions::<vector_2e1d___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_23365(this: *mut Self) {
        vector_2e1d___destroy_vector::__Cr_call_f569f(&mut vector_2e1d___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_f3ef6(this: *mut Self) {
        Self::__base_destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr(
            this,
            __vector_layout_ec0e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        let mut soon_to_be_end = __vector_layout_ec0e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_375c>::destroy_2e84(
                *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ec0e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_a0870(this: *mut Self, __n: usize) {
        let mut tx = vector_2e1d__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> != new_end {
            allocator_traits::<allocator_375c>::construct_97c9(
                *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_11751(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_7d83);
            __split_buffer_7d83::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_ec0e::__relocate___split_buffer_7d83_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_5812(
        this: *mut Self,
        __args: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
        rt::local!(v, __split_buffer_7d83);
        __split_buffer_7d83::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0e77::end(v as *mut __split_buffer_size_layout_0e77);
        allocator_traits::<allocator_375c>::construct_1b09(
            *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0e77::__set_sentinel(v as *mut __split_buffer_size_layout_0e77, end);
        __vector_layout_ec0e::__relocate___split_buffer_7d83_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ec5a(
        this: *mut Self,
        __args: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) -> *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_375c>::construct_1b09(
                *__vector_layout_ec0e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ec0e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ec0e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_5812(this, __args);
        }
        __vector_layout_ec0e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_9c23 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_6817d(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_b12d::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_9c23___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_9c23___destroy_vector>(
            &raw mut guard,
            vector_9c23___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_28836(this, __n);
        }
        __exception_guard_noexceptions::<vector_9c23___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cbb88(this: *mut Self) {
        vector_9c23___destroy_vector::__Cr_call_82796(&mut vector_9c23___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_885fe(this: *mut Self) {
        Self::__base_destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr(
            this,
            __vector_layout_b12d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let mut soon_to_be_end = __vector_layout_b12d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_3db1>::destroy_6d7d(
                *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b12d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_28836(this: *mut Self, __n: usize) {
        let mut tx = vector_9c23__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> != new_end {
            allocator_traits::<allocator_3db1>::construct_af05(
                *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_d41f7(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_e277);
            __split_buffer_e277::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_b12d::__relocate___split_buffer_e277_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_b254(
        this: *mut Self,
        __args: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
        rt::local!(v, __split_buffer_e277);
        __split_buffer_e277::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7942::end(v as *mut __split_buffer_size_layout_7942);
        allocator_traits::<allocator_3db1>::construct_a560(
            *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7942::__set_sentinel(v as *mut __split_buffer_size_layout_7942, end);
        __vector_layout_b12d::__relocate___split_buffer_e277_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_7289(
        this: *mut Self,
        __args: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) -> *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_3db1>::construct_a560(
                *__vector_layout_b12d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b12d::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b12d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_b254(this, __args);
        }
        __vector_layout_b12d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_f5f1 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_22d8f(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_5ac8::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_f5f1___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_f5f1___destroy_vector>(
            &raw mut guard,
            vector_f5f1___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_38b90(this, __n);
        }
        __exception_guard_noexceptions::<vector_f5f1___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_38b90(this: *mut Self, __n: usize) {
        let mut tx = vector_f5f1__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicPersistent<GCed, StrongPersistentPolicy> != new_end {
            allocator_traits::<allocator_ce71>::construct_0642(
                *__vector_layout_5ac8::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_c42b5(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_cea7);
            __split_buffer_cea7::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_5ac8::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_5ac8::__relocate___split_buffer_cea7_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_5a38(
        this: *mut Self,
        __args: *const BasicPersistent<GCed, StrongPersistentPolicy>,
    ) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
        rt::local!(v, __split_buffer_cea7);
        __split_buffer_cea7::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5ac8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_bcc0::end(v as *mut __split_buffer_size_layout_bcc0);
        allocator_traits::<allocator_ce71>::construct_5aa8(
            *__vector_layout_5ac8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_bcc0::__set_sentinel(v as *mut __split_buffer_size_layout_bcc0, end);
        __vector_layout_5ac8::__relocate___split_buffer_cea7_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_b6ff(
        this: *mut Self,
        __args: *const BasicPersistent<GCed, StrongPersistentPolicy>,
    ) -> *mut BasicPersistent<GCed, StrongPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_ce71>::construct_5aa8(
                *__vector_layout_5ac8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5ac8::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5ac8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_5a38(this, __args);
        }
        __vector_layout_5ac8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_00e3 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_0c6b7(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_5516::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_00e3___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_00e3___destroy_vector>(
            &raw mut guard,
            vector_00e3___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_38a6a(this, __n);
        }
        __exception_guard_noexceptions::<vector_00e3___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_38a6a(this: *mut Self, __n: usize) {
        let mut tx = vector_00e3__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicPersistent<GCed, WeakPersistentPolicy> != new_end {
            allocator_traits::<allocator_75ea>::construct_9234(
                *__vector_layout_5516::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_1ad9d(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_8334);
            __split_buffer_8334::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_5516::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_5516::__relocate___split_buffer_8334_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_d61f(
        this: *mut Self,
        __args: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
        rt::local!(v, __split_buffer_8334);
        __split_buffer_8334::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5516::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7f58::end(v as *mut __split_buffer_size_layout_7f58);
        allocator_traits::<allocator_75ea>::construct_9810(
            *__vector_layout_5516::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7f58::__set_sentinel(v as *mut __split_buffer_size_layout_7f58, end);
        __vector_layout_5516::__relocate___split_buffer_8334_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_9a9f(
        this: *mut Self,
        __args: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) -> *mut BasicPersistent<GCed, WeakPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_75ea>::construct_9810(
                *__vector_layout_5516::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5516::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5516::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_d61f(this, __args);
        }
        __vector_layout_5516::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_f70f {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_bd698(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_efc6::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_f70f___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_f70f___destroy_vector>(
            &raw mut guard,
            vector_f70f___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_ac61b(this, __n);
        }
        __exception_guard_noexceptions::<vector_f70f___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ac61b(this: *mut Self, __n: usize) {
        let mut tx = vector_f70f__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicPersistent_GCed_131072_161b != new_end {
            allocator_traits::<allocator<BasicPersistent_GCed_131072_161b>>::construct_440d(
                *__vector_layout_efc6::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_f974 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_26745(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_9532::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_f974___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_f974___destroy_vector>(
            &raw mut guard,
            vector_f974___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_7c441(this, __n);
        }
        __exception_guard_noexceptions::<vector_f974___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_7c441(this: *mut Self, __n: usize) {
        let mut tx = vector_f974__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const BasicPersistent_GCed_8_StrongPersistentPolicy != new_end {
            allocator_traits::<allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>>::construct_26f2(
                *__vector_layout_9532::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_map_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_0b1de(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_map_i32_i32_2a6f::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_map_i32_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_map_i32_i32___destroy_vector>(
            &raw mut guard,
            vector_map_i32_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_4891a(this, __n);
        }
        __exception_guard_noexceptions::<vector_map_i32_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_89f12(this: *mut Self) {
        vector_map_i32_i32___destroy_vector::__Cr_call_b1e71(&mut vector_map_i32_i32___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_1683b(this: *mut Self) {
        Self::__base_destruct_at_end_map_i32_i32_ptr(
            this,
            __vector_layout_map_i32_i32_2a6f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_map_i32_i32_ptr(this: *mut Self, __new_last: *mut map_i32_i32) {
        let mut soon_to_be_end = __vector_layout_map_i32_i32_2a6f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<map_i32_i32>>::destroy_map_i32_i32_0(
                *__vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_map_i32_i32_2a6f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_4891a(this: *mut Self, __n: usize) {
        let mut tx = vector_map_i32_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const map_i32_i32 != new_end {
            allocator_traits::<allocator<map_i32_i32>>::construct_map_i32_i32_0(
                *__vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_3cbb5(this: *mut Self) -> *mut map_i32_i32 {
        rt::local!(v, __Cr___split_buffer_03b59<map_i32_i32>);
        __Cr___split_buffer_03b59::<map_i32_i32>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b6c5::end(v as *mut __split_buffer_size_layout_b6c5);
        allocator_traits::<allocator<map_i32_i32>>::construct_map_i32_i32_0(
            *__vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_b6c5::__set_sentinel(v as *mut __split_buffer_size_layout_b6c5, end);
        __vector_layout_map_i32_i32_2a6f::__relocate___split_buffer_map_i32_i32_3fdc_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_b29a2(this: *mut Self) -> *mut map_i32_i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<map_i32_i32>>::construct_map_i32_i32_0(
                *__vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_map_i32_i32_2a6f::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_map_i32_i32_2a6f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_3cbb5(this);
        }
        __vector_layout_map_i32_i32_2a6f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_optional_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_aa30b(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_optional_i32_0a83::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_optional_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_optional_i32___destroy_vector>(
            &raw mut guard,
            vector_optional_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_9cc09(this, __n);
        }
        __exception_guard_noexceptions::<vector_optional_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_9cc09(this: *mut Self, __n: usize) {
        let mut tx = vector_optional_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __Cr_optional_15d95<i32> != new_end {
            allocator_traits_allocator_optional_i32::construct_optional_i32_0(
                *__vector_layout_optional_i32_0a83::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_unique_ptr_MutexTestThread {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_5b75b(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_b95a::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_unique_ptr_MutexTestThread___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_unique_ptr_MutexTestThread___destroy_vector>(
            &raw mut guard,
            vector_unique_ptr_MutexTestThread___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_4d281(this, __n);
        }
        __exception_guard_noexceptions::<vector_unique_ptr_MutexTestThread___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f09c4(this: *mut Self) {
        vector_unique_ptr_MutexTestThread___destroy_vector::__Cr_call_195b6(
            &mut vector_unique_ptr_MutexTestThread___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_f80a0(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_MutexTestThread_ptr(
            this,
            __vector_layout_b95a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_MutexTestThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_MutexTestThread,
    ) {
        let mut soon_to_be_end = __vector_layout_b95a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_MutexTestThread>>::destroy_unique_ptr_MutexTestThread_0(
                *__vector_layout_b95a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b95a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Global_Function {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_d1751(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_Global_Function_29bd::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_Global_Function___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_Global_Function___destroy_vector>(
            &raw mut guard,
            vector_Global_Function___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_f9784(this, __n);
        }
        __exception_guard_noexceptions::<vector_Global_Function___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f9784(this: *mut Self, __n: usize) {
        let mut tx = vector_Global_Function__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const Global<Function> != new_end {
            allocator_traits_allocator_Global_Function::construct_Global_Function_0(
                *__vector_layout_Global_Function_29bd::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_TracedReference_Object {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_14b16(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_6824::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_TracedReference_Object___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_TracedReference_Object___destroy_vector>(
            &raw mut guard,
            vector_TracedReference_Object___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_8792f(this, __n);
        }
        __exception_guard_noexceptions::<vector_TracedReference_Object___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_8792f(this: *mut Self, __n: usize) {
        let mut tx = vector_TracedReference_Object__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const TracedReference<Object> != new_end {
            allocator_traits_allocator_TracedReference_Object::construct_TracedReference_Object_0(
                *__vector_layout_6824::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_976d8(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<TracedReference<Object>>);
            __Cr___split_buffer_03b59::<TracedReference<Object>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_6824::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_6824::__relocate___split_buffer_bed3_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_Local_Object_ref(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        rt::local!(v, __Cr___split_buffer_03b59<TracedReference<Object>>);
        __Cr___split_buffer_03b59::<TracedReference<Object>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6824::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a065::end(v as *mut __split_buffer_size_layout_a065);
        allocator_traits_allocator_TracedReference_Object::construct_56d1(
            *__vector_layout_6824::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a065::__set_sentinel(v as *mut __split_buffer_size_layout_a065, end);
        __vector_layout_6824::__relocate___split_buffer_bed3_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_Local_Object_ref(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_TracedReference_Object::construct_56d1(
                *__vector_layout_6824::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6824::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_6824::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_Local_Object_ref(this, __args, __args_2);
        }
        __vector_layout_6824::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TestClass1 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_4d379(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_TestClass1_allocator_TestClass1::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_TestClass1___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_TestClass1___destroy_vector>(
            &raw mut guard,
            vector_TestClass1___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_usize_f9aeb(this, __n);
        }
        __exception_guard_noexceptions::<vector_TestClass1___destroy_vector>::__complete(&raw mut guard);
    }
}

impl vector_Wrapped_574a {
    #[inline]
    pub unsafe fn ctor_usize_StrongRootAllocator_Wrapped_ref(
        this: *mut Self,
        __n: usize,
        __a: StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
    ) {
        (*this).__layout_ = __vector_layout_Wrapped_b0e8::__Cr_new_T_762a9(__a);
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_Wrapped_574a___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_Wrapped_574a___destroy_vector>(
            &raw mut guard,
            vector_Wrapped_574a___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_b625f(this, __n);
            Self::__Cr___construct_at_end_usize_f9aeb(this, __n);
        }
        __exception_guard_noexceptions::<vector_Wrapped_574a___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c2247(this: *mut Self) {
        vector_Wrapped_574a___destroy_vector::__Cr_call_ec392(&mut vector_Wrapped_574a___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_b625f(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__Cr___throw_length_error_4a67f();
        }
        let allocation =
            __allocate_at_least_5384(__vector_layout_Wrapped_b0e8::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_Wrapped_b0e8::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(this: *mut Self, __n: usize, __a: RecyclingZoneAllocator<i32>) {
        (*this).__layout_ = __vector_layout_i32_RecyclingZoneAllocator_i32::new(__a);
        let mut guard =
            rt::room!(__exception_guard_noexceptions<vector_i32_RecyclingZoneAllocator_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32_RecyclingZoneAllocator_i32___destroy_vector>(
            &raw mut guard,
            vector_i32_RecyclingZoneAllocator_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_f196f(this, __n);
            Self::__Cr___construct_at_end_usize_f86e7(this, __n);
        }
        __exception_guard_noexceptions::<vector_i32_RecyclingZoneAllocator_i32___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e1c9b(this: *mut Self) {
        vector_i32_RecyclingZoneAllocator_i32___destroy_vector::__Cr_call_98fb8(
            &mut vector_i32_RecyclingZoneAllocator_i32___destroy_vector::new(this),
        );
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn __Cr_push_back_i32_ref_23fa6(this: *mut Self, __x: *const i32) {
        Self::__Cr_emplace_back_i32_ref_i32_ref_1091_78b46(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_f196f(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __Cr___allocate_at_least_T_usize_45_a6fd3::<i32>(
            __vector_layout_i32_RecyclingZoneAllocator_i32::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_i32_RecyclingZoneAllocator_i32::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_497df(
        this: *mut Self,
        __args: *const i32,
    ) -> *mut i32 {
        rt::local!(v, __split_buffer_i32_1aae);
        __split_buffer_i32_1aae::ctor_RecyclingZoneAllocator_i32_ref(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_i32_RecyclingZoneAllocator_i32::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_88fd::end(v as *mut __split_buffer_size_layout_88fd);
        allocator_traits::<RecyclingZoneAllocator<i32>>::__Cr_construct_T_T_T_361_17111::<
            *mut RecyclingZoneAllocator<i32>,
            i32,
        >(__vector_layout_i32_RecyclingZoneAllocator_i32::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_88fd::__set_sentinel(v as *mut __split_buffer_size_layout_88fd, end);
        __vector_layout_i32_RecyclingZoneAllocator_i32::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i32_ref_i32_ref_1091_78b46(this: *mut Self, __args: *const i32) -> *mut i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<RecyclingZoneAllocator<i32>>::__Cr_construct_T_T_T_361_17111::<
                *mut RecyclingZoneAllocator<i32>,
                i32,
            >(
                __vector_layout_i32_RecyclingZoneAllocator_i32::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i32_RecyclingZoneAllocator_i32::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_i32_RecyclingZoneAllocator_i32::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_497df(this, __args);
        }
        __vector_layout_i32_RecyclingZoneAllocator_i32::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize, __a: ZoneAllocator<i32>) {
        (*this).__layout_ = __vector_layout_i32_ZoneIntAllocator::new(__a);
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i32_ZoneIntAllocator___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32_ZoneIntAllocator___destroy_vector>(
            &raw mut guard,
            vector_i32_ZoneIntAllocator___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_eaabf(this, __n);
            Self::__Cr___construct_at_end_usize_f86e7(this, __n);
        }
        __exception_guard_noexceptions::<vector_i32_ZoneIntAllocator___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_81b54(this: *mut Self) {
        vector_i32_ZoneIntAllocator___destroy_vector::__Cr_call_7472c(
            &mut vector_i32_ZoneIntAllocator___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_i32_ref_21c4a(this: *mut Self, __x: *const i32) {
        Self::__Cr_emplace_back_i32_ref_i32_ref_1091_258d1(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_eaabf(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_ZoneIntAllocator_cccf(
            __vector_layout_i32_ZoneIntAllocator::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_i32_ZoneIntAllocator::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_07f71(
        this: *mut Self,
        __args: *const i32,
    ) -> *mut i32 {
        rt::local!(v, __split_buffer_i32_9647);
        __split_buffer_i32_9647::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_i32_ZoneIntAllocator::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a6f0::end(v as *mut __split_buffer_size_layout_a6f0);
        allocator_traits::<ZoneAllocator<i32>>::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<i32>, i32>(
            __vector_layout_i32_ZoneIntAllocator::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a6f0::__set_sentinel(v as *mut __split_buffer_size_layout_a6f0, end);
        __vector_layout_i32_ZoneIntAllocator::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i32_ref_i32_ref_1091_258d1(this: *mut Self, __args: *const i32) -> *mut i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<ZoneAllocator<i32>>::__Cr_construct_T_T_T_361_17111::<*mut ZoneAllocator<i32>, i32>(
                __vector_layout_i32_ZoneIntAllocator::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i32_ZoneIntAllocator::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_i32_ZoneIntAllocator::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_07f71(this, __args);
        }
        __vector_layout_i32_ZoneIntAllocator::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_e8887<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(this: *mut Self, __n: usize, __a: StrongRootAllocator_usize) {
        (*this).__layout_ = __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::new(__a);
        let mut guard =
            rt::room!(__exception_guard_noexceptions<vector_usize_StrongRootAllocator_usize___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_usize_StrongRootAllocator_usize___destroy_vector>(
            &raw mut guard,
            vector_usize_StrongRootAllocator_usize___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_d122f(this, __n);
            Self::__Cr___construct_at_end_usize_0514f(this, __n);
        }
        __exception_guard_noexceptions::<vector_usize_StrongRootAllocator_usize___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut usize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_d122f(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_e402(
            __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_0514f(this: *mut Self, __n: usize) {
        let mut tx = vector_usize_StrongRootAllocator_usize__ConstructTransaction::__Cr_new_T_usize_9782d(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const usize != new_end {
            allocator_traits::<StrongRootAllocator_usize>::construct_usize_ptr::<*mut StrongRootAllocator_usize>(
                __Cr___vector_layout_a0653::<usize, StrongRootAllocator_usize>::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_vector_bool {
    #[inline]
    pub unsafe fn ctor_usize_vector_bool_ref(this: *mut Self, __n: usize, __x: *const vector_bool) {
        (*this).__layout_ = __vector_layout_vector_bool_8fdb::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_vector_bool___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_vector_bool___destroy_vector>(
            &raw mut guard,
            vector_vector_bool___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_vector_bool_ref(this, __n, __x);
        }
        __exception_guard_noexceptions::<vector_vector_bool___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c9d78(this: *mut Self) {
        vector_vector_bool___destroy_vector::__Cr_call_9928a(&mut vector_vector_bool___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_6021f(this: *mut Self) {
        Self::__base_destruct_at_end_vector_bool_ptr(
            this,
            __vector_layout_vector_bool_8fdb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_bool_ptr(this: *mut Self, __new_last: *mut vector_bool) {
        let mut soon_to_be_end = __vector_layout_vector_bool_8fdb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_bool>>::destroy_vector_bool_0(
                *__vector_layout_vector_bool_8fdb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_bool_8fdb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_vector_bool_ref(this: *mut Self, __n: usize, __x: *const vector_bool) {
        let mut tx = vector_vector_bool__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const vector_bool != new_end {
            allocator_traits::<allocator<vector_bool>>::construct_vector_bool_vector_bool_ref_0(
                *__vector_layout_vector_bool_8fdb::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_0_iterator_iterator_211_d971c(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    ) {
        (*this).__layout_ = __vector_layout_i8_allocator_i8::new();
        let n = distance_iterator::<u8>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_aa2a6(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_aa2a6(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i8___destroy_vector>(
            &raw mut guard,
            vector_i8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_9bc1e(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<vector_i8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_9bc1e(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __n: usize,
    ) {
        let mut tx = vector_i8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_i8_570f(
            __vector_layout_i8_allocator_i8::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_DictionaryEntry_string {
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_0_iterator_iterator_211_399b2(
        this: *mut Self,
        __first: raw_hash_set_2a54_iterator,
        __last: raw_hash_set_2a54_iterator,
    ) {
        (*this).__layout_ = __vector_layout_6c29::new();
        let n = distance_iterator::<DictionaryEntry<basic_string<i8>>>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_0273f(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_19ebe(this: *mut Self) {
        vector_DictionaryEntry_string___destroy_vector::__Cr_call_3056d(
            &mut vector_DictionaryEntry_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_DictionaryEntry_string_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_6c29::__Cr_new_T_3ed6f(
            allocator_traits::<allocator_DictionaryEntry_string>::select_on_container_copy_construction(
                *__vector_layout_6c29::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_04e6(
            this,
            __vector_layout_6c29::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_6c29::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_DictionaryEntry_string_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_DictionaryEntry_string_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_DictionaryEntry_string_ref(this: *mut Self, __x: *mut DictionaryEntry<basic_string<i8>>) {
        Self::emplace_back_DictionaryEntry_string(this, __x);
    }

    #[inline]
    pub unsafe fn insert_9df3(
        this: *mut Self,
        __position: __wrap_iter_const_DictionaryEntry_string_ptr,
        __first: __wrap_iter_const_DictionaryEntry_string_ptr,
        __last: __wrap_iter_const_DictionaryEntry_string_ptr,
    ) -> __wrap_iter_DictionaryEntry_string_ptr {
        Self::__insert_with_size_1ee4(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<DictionaryEntry<basic_string<i8>>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_b608a(this: *mut Self) {
        Self::__base_destruct_at_end_DictionaryEntry_string_ptr(
            this,
            __vector_layout_6c29::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_0273f(
        this: *mut Self,
        __first: raw_hash_set_2a54_iterator,
        __last: raw_hash_set_2a54_iterator,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DictionaryEntry_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DictionaryEntry_string___destroy_vector>(
            &raw mut guard,
            vector_DictionaryEntry_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_1fb33(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<vector_DictionaryEntry_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_04e6(
        this: *mut Self,
        __first: *const DictionaryEntry<basic_string<i8>>,
        __last: *const DictionaryEntry<basic_string<i8>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DictionaryEntry_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DictionaryEntry_string___destroy_vector>(
            &raw mut guard,
            vector_DictionaryEntry_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_07db(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_DictionaryEntry_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_a4b9(
        this: *mut Self,
        __first: __wrap_iter_const_DictionaryEntry_string_ptr,
        __n: isize,
        __position: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __copy_n_47c3(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DictionaryEntry_string_ptr(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        let mut soon_to_be_end = __vector_layout_6c29::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_DictionaryEntry_string>::destroy_DictionaryEntry_string_0(
                *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6c29::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_ce1cd(this: *mut Self) {
        if !__vector_layout_6c29::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_b608a(this);
            allocator_traits::<allocator_DictionaryEntry_string>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6c29::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_6c29::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_1fb33(
        this: *mut Self,
        __first: raw_hash_set_2a54_iterator,
        __last: raw_hash_set_2a54_iterator,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_d5bf(
            __vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_07db(
        this: *mut Self,
        __first: *const DictionaryEntry<basic_string<i8>>,
        __last: *const DictionaryEntry<basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_25bf(
            __vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_b956(
        this: *mut Self,
        __first: __wrap_iter_const_DictionaryEntry_string_ptr,
        __last: __wrap_iter_const_DictionaryEntry_string_ptr,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8949(
            __vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_DictionaryEntry_string_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_ce1cd(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_6c29::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_DictionaryEntry_string(
        this: *mut Self,
        __args: *mut DictionaryEntry<basic_string<i8>>,
    ) -> *mut DictionaryEntry<basic_string<i8>> {
        rt::local!(v, __split_buffer_e7e6);
        __split_buffer_e7e6::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_150c::end(v as *mut __split_buffer_size_layout_150c);
        allocator_traits::<allocator_DictionaryEntry_string>::construct_f609(
            *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_150c::__set_sentinel(v as *mut __split_buffer_size_layout_150c, end);
        __vector_layout_6c29::__relocate___split_buffer_e7e6_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_DictionaryEntry_string(
        this: *mut Self,
        __args: *mut DictionaryEntry<basic_string<i8>>,
    ) -> *mut DictionaryEntry<basic_string<i8>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_DictionaryEntry_string>::construct_f609(
                *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6c29::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6c29::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_DictionaryEntry_string(this, __args);
        }
        __vector_layout_6c29::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_DictionaryEntry_string_ptr(
        this: *mut Self,
        __from_s: *mut DictionaryEntry<basic_string<i8>>,
        __from_e: *mut DictionaryEntry<basic_string<i8>>,
        __to: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        let old_last = __vector_layout_6c29::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_DictionaryEntry_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator_DictionaryEntry_string>::construct_f609(
                    *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_4efd(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_1ee4(
        this: *mut Self,
        __position: __wrap_iter_const_DictionaryEntry_string_ptr,
        __first: __wrap_iter_const_DictionaryEntry_string_ptr,
        __last: __wrap_iter_const_DictionaryEntry_string_ptr,
        __n: isize,
    ) -> __wrap_iter_DictionaryEntry_string_ptr {
        let mut p = __vector_layout_6c29::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            DictionaryEntry<basic_string<i8>>,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_6c29::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_6c29::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<DictionaryEntry<basic_string<i8>>>(__first, dx);
                    Self::__construct_at_end_b956(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_DictionaryEntry_string_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_a4b9(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_DictionaryEntry_string_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_a4b9(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer_e7e6);
                __split_buffer_e7e6::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_6c29::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_6c29::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_e7e6::__construct_at_end_with_size_aee5(v, __first, __n as usize);
                p = __vector_layout_6c29::__relocate_with_pivot___split_buffer_e7e6_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_0_iterator_iterator_211_94239(
        this: *mut Self,
        __first: raw_hash_set_939e_iterator,
        __last: raw_hash_set_939e_iterator,
    ) {
        (*this).__layout_ = __vector_layout_7250::new();
        let n = distance_iterator::<DictionaryEntry<vector_JsType>>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_98469(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor_vector_DictionaryEntry_vector_u8_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_7250::__Cr_new_T_3ed6f(allocator_traits_a3f5::select_on_container_copy_construction(
                *__vector_layout_7250::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_c740(
            this,
            __vector_layout_7250::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_7250::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn insert_0394(
        this: *mut Self,
        __position: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    ) -> __wrap_iter<*mut DictionaryEntry<vector_JsType>> {
        Self::__insert_with_size_748f(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<DictionaryEntry<vector_JsType>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_98469(
        this: *mut Self,
        __first: raw_hash_set_939e_iterator,
        __last: raw_hash_set_939e_iterator,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DictionaryEntry_vector_u8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DictionaryEntry_vector_u8___destroy_vector>(
            &raw mut guard,
            vector_DictionaryEntry_vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_f8d40(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<vector_DictionaryEntry_vector_u8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_c740(
        this: *mut Self,
        __first: *const DictionaryEntry<vector_JsType>,
        __last: *const DictionaryEntry<vector_JsType>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DictionaryEntry_vector_u8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DictionaryEntry_vector_u8___destroy_vector>(
            &raw mut guard,
            vector_DictionaryEntry_vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_72fb(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_DictionaryEntry_vector_u8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_cd87(
        this: *mut Self,
        __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __n: isize,
        __position: *mut DictionaryEntry<vector_JsType>,
    ) {
        __copy_n_7b1a(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_f8d40(
        this: *mut Self,
        __first: raw_hash_set_939e_iterator,
        __last: raw_hash_set_939e_iterator,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_vector_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_514b(
            __vector_layout_7250::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_72fb(
        this: *mut Self,
        __first: *const DictionaryEntry<vector_JsType>,
        __last: *const DictionaryEntry<vector_JsType>,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_vector_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_4466(
            __vector_layout_7250::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_d738(
        this: *mut Self,
        __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __n: usize,
    ) {
        let mut tx = vector_DictionaryEntry_vector_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_3e96(
            __vector_layout_7250::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_748f(
        this: *mut Self,
        __position: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __n: isize,
    ) -> __wrap_iter<*mut DictionaryEntry<vector_JsType>> {
        let mut p = __vector_layout_7250::__begin_ptr(&raw mut (*this).__layout_).offset(__Cr_op_sub_T_T_218_e6543::<
            DictionaryEntry<vector_JsType>,
        >(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n <= __vector_layout_7250::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_7250::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<DictionaryEntry<vector_JsType>>(__first, dx);
                    Self::__construct_at_end_d738(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_a11bd(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_cd87(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_a11bd(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_cd87(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>>);
                __Cr___split_buffer_03b59::<DictionaryEntry<vector_JsType>>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_7250::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_7250::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DictionaryEntry<vector_JsType>>::__construct_at_end_with_size_1aa9(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_7250::__Cr___relocate_with_pivot_T_T_a6d11(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_0_iterator_iterator_211_39a8f(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    ) {
        (*this).__layout_ = __vector_layout_i32_allocator_i32::new();
        let n = distance_iterator::<u32>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_00156(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor_Iterator__0(
        this: *mut Self,
        __first: SparseBitVector_Iterator_,
        __last: SparseBitVector_Iterator_,
    ) {
        (*this).__layout_ = __vector_layout_i32_allocator_i32::new();
        let n = distance_Iterator_(__first, __last) as usize;
        Self::__init_with_size_Iterator__Iterator_(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_00156(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32___destroy_vector>(
            &raw mut guard,
            vector_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_10b2d(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<vector_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_Iterator__Iterator_(
        this: *mut Self,
        __first: SparseBitVector_Iterator_,
        __last: SparseBitVector_Iterator_,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_i32___destroy_vector>(
            &raw mut guard,
            vector_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_Iterator__Iterator_(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_iterator_iterator_usize_919_10b2d(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __n: usize,
    ) {
        let mut tx = vector_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_i32_852a(
            __vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_Iterator__Iterator_(
        this: *mut Self,
        __first: SparseBitVector_Iterator_,
        __last: SparseBitVector_Iterator_,
        __n: usize,
    ) {
        let mut tx = vector_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_i32_9b69(
            __vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn ctor___wrap_iter_const_path_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const path>,
        __last: __wrap_iter<*const path>,
    ) {
        (*this).__layout_ = __vector_layout_path_allocator_path::new();
        let n = __Cr_distance_T_T_73_c1179::<path>(__first, __last) as usize;
        Self::__init_with_size_3582(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_3582(
        this: *mut Self,
        __first: __wrap_iter<*const path>,
        __last: __wrap_iter<*const path>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_path___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_path___destroy_vector>(
            &raw mut guard,
            vector_path___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3827(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_path___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3827(
        this: *mut Self,
        __first: __wrap_iter<*const path>,
        __last: __wrap_iter<*const path>,
        __n: usize,
    ) {
        let mut tx = vector_path__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_path_3898(
            __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn ctor_6eaa(this: *mut Self, __first: *const pair<u32, i32>, __last: *const pair<u32, i32>) {
        (*this).__layout_ = __vector_layout_be4e::new();
        let n = __Cr_distance_T_T_73_8171f::<pair<u32, i32>>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_addb3(this, __first, __last, n);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn ctor_142f(
        this: *mut Self,
        __first: __wrap_iter_const_string_view_ptr,
        __last: __wrap_iter_const_string_view_ptr,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = __Cr_distance_T_T_73_c1179::<basic_string_view<i8, char_traits_i8>>(__first, __last) as usize;
        Self::__init_with_size_cd51(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_cd51(
        this: *mut Self,
        __first: __wrap_iter_const_string_view_ptr,
        __last: __wrap_iter_const_string_view_ptr,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_eb2a(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }
}

impl vector_JsType {
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_0_iterator_iterator_211_c3676(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    ) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = distance_iterator::<u8>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_9c6b6(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_8171f::<i8>(__first, __last) as usize;
        Self::__init_with_size_const_i8_ptr_const_i8_ptr(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_d2a2d::<i8>(__first, __last) as usize;
        Self::__init_with_size_6d2f(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_c1179::<i8>(__first, __last) as usize;
        Self::__init_with_size_1b4d(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
    ) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_d2a2d::<u8>(__first, __last) as usize;
        Self::__init_with_size_c6ad(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr_u8_ref(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __x: *const u8,
    ) -> __wrap_iter<*mut u8> {
        Self::emplace_u8_ref(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_iterator_iterator_usize_630_9c6b6(
        this: *mut Self,
        __first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __last: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_usize_919_ffdbd(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_919_fb4e7(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_6d2f(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__construct_at_end_f3f5(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_1b4d(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__construct_at_end_f88a(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_c6ad(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_610c3(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_u8_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut u8> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<u8>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
            Self::__destruct_at_end(
                this,
                __Cr_move__T_T_T_118_fe517(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<u8>(__last, __first)),
                    __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_u8_ref(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __args: *const u8,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_4fa8d(this, __args);
            } else {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_02869(this, p, end, p.add(1));
                *p = *__temp_value::<u8>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<u8>);
            __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<u8>::emplace_back_u8_ref(v, __args);
            p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_TestCaseData {
    #[inline]
    pub unsafe fn ctor_const_TestCaseData_ptr_0(
        this: *mut Self,
        __first: *const TestCaseData,
        __last: *const TestCaseData,
    ) {
        (*this).__layout_ = __vector_layout_TestCaseData_9b6d::new();
        let n = __Cr_distance_T_T_73_8171f::<TestCaseData>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_264e1(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_0d6f___destroy_vector {
    pub __vec_: *mut vector_0d6f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_1f82___destroy_vector {
    pub __vec_: *mut vector_1f82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_a416___destroy_vector {
    pub __vec_: *mut vector_a416,
}

impl vector_0d6f___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_0d6f) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_9015::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_0d6f::__Cr_clear_794e5((*this).__vec_);
            allocator_traits::<allocator<variant_d3fa>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9015::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9015::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_0d6f::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_1f82___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_1f82) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_0cd9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_1f82::__Cr_clear_8b3b6((*this).__vec_);
            allocator_traits::<allocator<variant_e1d0>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0cd9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0cd9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_1f82::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_a416___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_a416) -> Self { Self { __vec_: __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_35c1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_a416::clear((*this).__vec_);
            allocator_traits::<allocator<variant_37e9>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_35c1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_35c1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_a416::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Value___destroy_vector_8f960 {
    #[inline]
    pub unsafe fn __Cr_call_3b315(this: *mut Self) {
        if !__Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Value_e452e::__Cr_clear_11a68((*this).__vec_);
            allocator_traits::<allocator<Value>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Value_e452e::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_TestCase___destroy_vector_29e7c {
    #[inline]
    pub unsafe fn __Cr_call_4cb0d(this: *mut Self) {
        if !__Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_TestCase_af2b2::__Cr_clear_011b6((*this).__vec_);
            allocator_traits::<allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_TestCase_af2b2::capacity((*this).__vec_));
        }
    }
}

impl __Cr_vector_TestCase___destroy_vector_e8d2e {
    #[inline]
    pub unsafe fn __Cr_call_ded9b(this: *mut Self) {
        if !__Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_TestCase_dd348::__Cr_clear_6dc22((*this).__vec_);
            allocator_traits::<allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_TestCase_dd348::capacity((*this).__vec_));
        }
    }
}

impl __Cr_vector_TestCase___destroy_vector_4914d {
    #[inline]
    pub unsafe fn __Cr_call_00a9b(this: *mut Self) {
        if !__Cr___vector_layout_TestCase_allocator_TestCase_69eda::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_TestCase_9bb8e::__Cr_clear_523b5((*this).__vec_);
            allocator_traits::<allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_TestCase_allocator_TestCase_69eda::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_TestCase_allocator_TestCase_69eda::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_TestCase_9bb8e::capacity((*this).__vec_));
        }
    }
}

impl __Cr_vector_TestCase___destroy_vector_a8df2 {
    #[inline]
    pub unsafe fn __Cr_call_fa20e(this: *mut Self) {
        if !__Cr___vector_layout_TestCase_allocator_TestCase_64e17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_TestCase_a292e::__Cr_clear_05f99((*this).__vec_);
            allocator_traits::<allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_TestCase_allocator_TestCase_64e17::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_TestCase_allocator_TestCase_64e17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_TestCase_a292e::capacity((*this).__vec_));
        }
    }
}

impl vector_Wrapped_574a___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ec392(this: *mut Self) {
        if !__vector_layout_Wrapped_b0e8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Wrapped_574a::__Cr_clear_b473f((*this).__vec_);
            allocator_traits::<
                StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
            >::__Cr_deallocate_T_T_usize_64ce3(
                __vector_layout_Wrapped_b0e8::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Wrapped_b0e8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Wrapped_574a::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_UnrecognizedFlag___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7ad79(this: *mut Self) {
        if !__vector_layout_UnrecognizedFlag_d747::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_UnrecognizedFlag::__Cr_clear_bb9dc((*this).__vec_);
            allocator_traits::<allocator<UnrecognizedFlag>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_UnrecognizedFlag_d747::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_UnrecognizedFlag_d747::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_UnrecognizedFlag::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Block___destroy_vector_2ace4 {
    #[inline]
    pub unsafe fn __Cr_call_59e58(this: *mut Self) {
        if !__Cr___vector_layout_Block_allocator_Block_d7422::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Block_04348::__Cr_clear_2bc6c((*this).__vec_);
            allocator_traits::<allocator<Block>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Block_allocator_Block_d7422::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Block_04348::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_2e1d___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f569f(this: *mut Self) {
        if !__vector_layout_ec0e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_2e1d::__Cr_clear_f3ef6((*this).__vec_);
            allocator_traits::<allocator_375c>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ec0e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ec0e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_2e1d::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_9c23___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_82796(this: *mut Self) {
        if !__vector_layout_b12d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_9c23::__Cr_clear_885fe((*this).__vec_);
            allocator_traits::<allocator_3db1>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b12d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b12d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_9c23::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0e34a(this: *mut Self) {
        if !__vector_layout_CopyableAny_ef50::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CopyableAny::__Cr_clear_5c030((*this).__vec_);
            allocator_traits::<allocator<CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_CopyableAny_ef50::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_CopyableAny_ef50::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DictionaryEntry_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3056d(this: *mut Self) {
        if !__vector_layout_6c29::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DictionaryEntry_string::__Cr_clear_b608a((*this).__vec_);
            allocator_traits::<allocator_DictionaryEntry_string>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6c29::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6c29::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DictionaryEntry_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_FilePathAndData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f3485(this: *mut Self) {
        if !__vector_layout_FilePathAndData_c6a3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_FilePathAndData::__Cr_clear_a6774((*this).__vec_);
            allocator_traits::<allocator<FilePathAndData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_FilePathAndData_c6a3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_FilePathAndData_c6a3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_FilePathAndData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Input___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_4423a(this: *mut Self) {
        if !__vector_layout_Input_allocator_Input::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Input::__Cr_clear_64f57((*this).__vec_);
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Input_allocator_Input::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Input_allocator_Input::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Input::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_State___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_92c58(this: *mut Self) {
        if !__vector_layout_State_allocator_State::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_State::__Cr_clear_b2ab9((*this).__vec_);
            allocator_traits::<allocator<RegexpDFA_State>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_State_allocator_State::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_State_allocator_State::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_State::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_StateTransition___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_07101(this: *mut Self) {
        if !__vector_layout_StateTransition_41f1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_StateTransition::__Cr_clear_a7e29((*this).__vec_);
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_StateTransition_41f1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_StateTransition_41f1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_StateTransition::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ASTNode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e9c41(this: *mut Self) {
        if !__vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ASTNode::__Cr_clear_e997d((*this).__vec_);
            allocator_traits::<allocator<ASTNode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ASTNode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_IRObject___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b5902(this: *mut Self) {
        if !__vector_layout_IRObject_allocator_IRObject::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_IRObject::__Cr_clear_a774d((*this).__vec_);
            allocator_traits::<allocator<IRObject>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_IRObject_allocator_IRObject::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_IRObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_i32_RecyclingZoneAllocator_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_98fb8(this: *mut Self) {
        if !__vector_layout_i32_RecyclingZoneAllocator_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_i32_RecyclingZoneAllocator_i32::clear((*this).__vec_);
            allocator_traits::<RecyclingZoneAllocator<i32>>::__Cr_deallocate_T_T_usize_8f731(
                __vector_layout_i32_RecyclingZoneAllocator_i32::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_i32_RecyclingZoneAllocator_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_i32_RecyclingZoneAllocator_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_i32_ZoneIntAllocator___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7472c(this: *mut Self) {
        if !__vector_layout_i32_ZoneIntAllocator::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_i32_ZoneIntAllocator::clear((*this).__vec_);
        }
    }
}

impl vector_Frame___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5c754(this: *mut Self) {
        if !__vector_layout_Frame_allocator_Frame::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Frame::__Cr_clear_0184e((*this).__vec_);
            allocator_traits::<allocator<Frame>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Frame_allocator_Frame::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Frame::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Entry___destroy_vector_47bc2 {
    #[inline]
    pub unsafe fn __Cr_call_fa82a(this: *mut Self) {
        if !__Cr___vector_layout_Entry_allocator_Entry_b2dff::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Entry_53c04::__Cr_clear_68f42((*this).__vec_);
            allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_Entry_allocator_Entry_b2dff::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Entry_allocator_Entry_b2dff::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Entry_53c04::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_list_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_70e1d(this: *mut Self) {
        if !__vector_layout_list_CopyableAny_fc8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_list_CopyableAny::__Cr_clear_19e4e((*this).__vec_);
            allocator_traits::<allocator<list_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_list_CopyableAny_fc8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_list_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_e717___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_27578(this: *mut Self) {
        if !__vector_layout_d141::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_e717::__Cr_clear_1806d((*this).__vec_);
            allocator_traits::<allocator<list_6dd3>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d141::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d141::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_e717::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_list_tuple_string_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_237e1(this: *mut Self) {
        if !__vector_layout_0fc1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_list_tuple_string_CopyableAny::__Cr_clear_f4245((*this).__vec_);
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0fc1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0fc1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_list_tuple_string_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_957a___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9ff10(this: *mut Self) {
        if !__vector_layout_05a5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_957a::__Cr_clear_1d202((*this).__vec_);
            allocator_traits::<allocator<list_c7b7>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_05a5::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_05a5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_957a::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_358e___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_487ae(this: *mut Self) {
        if !__vector_layout_d879::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_358e::__Cr_clear_baf05((*this).__vec_);
            allocator_traits::<allocator<list_24c3>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d879::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d879::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_358e::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_map_i32_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b1e71(this: *mut Self) {
        if !__vector_layout_map_i32_i32_2a6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_map_i32_i32::__Cr_clear_1683b((*this).__vec_);
            allocator_traits::<allocator<map_i32_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_map_i32_i32_2a6f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_map_i32_i32_2a6f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_map_i32_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_map_string_Value___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_17094(this: *mut Self) {
        if !__vector_layout_map_string_Value_36c4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_map_string_Value::__Cr_clear_3e6ad((*this).__vec_);
            allocator_traits::<allocator<map_string_Value>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_map_string_Value_36c4::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_map_string_Value_36c4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_map_string_Value::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_optional_ASTNode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_002dc(this: *mut Self) {
        if !__vector_layout_optional_ASTNode_bbc6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_optional_ASTNode::__Cr_clear_340a8((*this).__vec_);
            allocator_traits::<allocator_optional_ASTNode>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_optional_ASTNode_bbc6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_optional_ASTNode_bbc6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_optional_ASTNode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_4495___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c8680(this: *mut Self) {
        if !__vector_layout_678f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_4495::__Cr_clear_7dd75((*this).__vec_);
            allocator_traits::<allocator<pair_span_const_u8_9d38>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_678f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_678f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_4495::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_string_Value___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0538e(this: *mut Self) {
        if !__vector_layout_ab17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_string_Value::__Cr_clear_1be32((*this).__vec_);
            allocator_traits::<allocator<pair_const_string_Value>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ab17::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ab17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_string_Value::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_vector_i32_vector_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_46779(this: *mut Self) {
        if !__vector_layout_f6aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_vector_i32_vector_i32::__Cr_clear_d3ab4((*this).__vec_);
            allocator_traits::<allocator_pair_vector_i32_vector_i32>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f6aa::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f6aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_vector_i32_vector_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_542c___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e91cc(this: *mut Self) {
        if !__vector_layout_89a4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_542c::__Cr_clear_40b72((*this).__vec_);
            allocator_traits::<allocator<pair_3bd7>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_89a4::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_89a4::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_542c::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_u32_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_854c0(this: *mut Self) {
        if !__vector_layout_pair_u32_string_dd1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_u32_string::__Cr_clear_5cfdb((*this).__vec_);
            allocator_traits::<allocator<pair_const_u32_string>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_pair_u32_string_dd1e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_pair_u32_string_dd1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_u32_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_set_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b87ee(this: *mut Self) {
        if !__vector_layout_set_i32_allocator_set_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_set_i32::__Cr_clear_58c8c((*this).__vec_);
            allocator_traits::<allocator<set_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_set_i32_allocator_set_i32::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_set_i32_allocator_set_i32::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_set_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_164e___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2181a(this: *mut Self) {
        if !__vector_layout_b27f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_164e::__Cr_clear_c9d69((*this).__vec_);
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b27f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b27f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_164e::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_9bb9___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c8f84(this: *mut Self) {
        if !__vector_layout_ba69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_9bb9::__Cr_clear_7f7e6((*this).__vec_);
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ba69::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ba69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_9bb9::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_CopyableAny_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5aab0(this: *mut Self) {
        if !__vector_layout_49ae::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_CopyableAny_CopyableAny::__Cr_clear_08a63((*this).__vec_);
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_49ae::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_49ae::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_CopyableAny_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_291a9(this: *mut Self) {
        if !__vector_layout_3d99::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_CopyableAny::__Cr_clear_ab70e((*this).__vec_);
            allocator_traits_allocator_tuple_CopyableAny::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3d99::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3d99::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_70a6___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_fefe7(this: *mut Self) {
        if !__vector_layout_f54d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_70a6::__Cr_clear_c6837((*this).__vec_);
            allocator_traits::<allocator<tuple_b38f>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f54d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f54d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_70a6::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_8c51___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_6c26b(this: *mut Self) {
        if !__vector_layout_5672::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_8c51::__Cr_clear_e466f((*this).__vec_);
            allocator_traits::<allocator<tuple_1705>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5672::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5672::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_8c51::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_a206___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bb76e(this: *mut Self) {
        if !__vector_layout_8cf9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_a206::__Cr_clear_2da42((*this).__vec_);
            allocator_traits::<allocator<tuple_c20e>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8cf9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8cf9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_a206::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_59b6___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_713a8(this: *mut Self) {
        if !__vector_layout_6d17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_59b6::__Cr_clear_0099f((*this).__vec_);
            allocator_traits::<allocator<tuple_5abf>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6d17::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6d17::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_59b6::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_7325___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_510b2(this: *mut Self) {
        if !__vector_layout_080f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_7325::__Cr_clear_0783c((*this).__vec_);
            allocator_traits::<allocator<tuple_8723>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_080f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_080f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_7325::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ef34___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_21b05(this: *mut Self) {
        if !__vector_layout_ad12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ef34::__Cr_clear_aedc2((*this).__vec_);
            allocator_traits::<allocator<tuple_292b>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ad12::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ad12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ef34::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_7d3a___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3128d(this: *mut Self) {
        if !__vector_layout_0a6e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_7d3a::__Cr_clear_a5d59((*this).__vec_);
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0a6e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0a6e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_7d3a::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_i32_i32_vector_u8_bool___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_09fd3(this: *mut Self) {
        if !__vector_layout_0a5a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_i32_i32_vector_u8_bool::__Cr_clear_453f5((*this).__vec_);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_0a5a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0a5a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_i32_i32_vector_u8_bool::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_i32_i32_vector_u8___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0d4c8(this: *mut Self) {
        if !__vector_layout_fdc6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_i32_i32_vector_u8::__Cr_clear_43439((*this).__vec_);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fdc6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fdc6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_i32_i32_vector_u8::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_list_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_94e10(this: *mut Self) {
        if !__vector_layout_c39f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_list_CopyableAny::__Cr_clear_a5eec((*this).__vec_);
            allocator_traits_allocator_tuple_list_CopyableAny::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_c39f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_c39f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_list_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_list_i32_list_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b45b0(this: *mut Self) {
        if !__vector_layout_9e5d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_list_i32_list_i32::__Cr_clear_f49e8((*this).__vec_);
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9e5d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9e5d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_list_i32_list_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_c082___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c1d01(this: *mut Self) {
        if !__vector_layout_5f8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_c082::__Cr_clear_cc62d((*this).__vec_);
            allocator_traits::<allocator<tuple_fff1>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5f8e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5f8e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_c082::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_e2f6___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_99f74(this: *mut Self) {
        if !__vector_layout_fc1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_e2f6::__Cr_clear_5ed46((*this).__vec_);
            allocator_traits_00ca::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fc1e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fc1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_e2f6::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_fd53___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9a45c(this: *mut Self) {
        if !__vector_layout_dc70::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_fd53::__Cr_clear_a1478((*this).__vec_);
            allocator_traits::<allocator<tuple_4b37>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_dc70::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_dc70::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_fd53::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_5554___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_92f3a(this: *mut Self) {
        if !__vector_layout_e0a2::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_5554::__Cr_clear_4f80e((*this).__vec_);
            allocator_traits::<allocator<tuple_7018>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e0a2::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e0a2::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_5554::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_82ca___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_be837(this: *mut Self) {
        if !__vector_layout_f623::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_82ca::__Cr_clear_f5ec3((*this).__vec_);
            allocator_traits_b670::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f623::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f623::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_82ca::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_9887___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_07c27(this: *mut Self) {
        if !__vector_layout_7064::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_9887::__Cr_clear_80710((*this).__vec_);
            allocator_traits::<allocator<tuple_5bd2>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_7064::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7064::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_9887::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_891e___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_09a6a(this: *mut Self) {
        if !__vector_layout_33cf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_891e::__Cr_clear_ca5e3((*this).__vec_);
            allocator_traits_ff4b::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_33cf::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_33cf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_891e::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_set_i32_set_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_39dca(this: *mut Self) {
        if !__vector_layout_3d43::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_set_i32_set_i32::__Cr_clear_b10f9((*this).__vec_);
            allocator_traits::<allocator<tuple_set_i32_set_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3d43::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3d43::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_set_i32_set_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_string_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7df0d(this: *mut Self) {
        if !__vector_layout_5826::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_string_CopyableAny::__Cr_clear_73b90((*this).__vec_);
            allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_5826::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5826::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_string_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_string_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0fc74(this: *mut Self) {
        if !__vector_layout_774e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_string_string::__Cr_clear_ce696((*this).__vec_);
            allocator_traits::<allocator<tuple_string_string>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_774e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_774e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_string_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_string_Flags_vector_u8___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e657d(this: *mut Self) {
        if !__vector_layout_9be6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_string_Flags_vector_u8::__Cr_clear_f1056((*this).__vec_);
            allocator_traits::<allocator<tuple_string_Flags_vector_u8>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_9be6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9be6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_string_Flags_vector_u8::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_string_Flags_vector_u16___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_60df6(this: *mut Self) {
        if !__vector_layout_e58b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_string_Flags_vector_u16::__Cr_clear_923b7((*this).__vec_);
            allocator_traits::<allocator<tuple_string_Flags_vector_u16>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e58b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e58b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_string_Flags_vector_u16::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f889d(this: *mut Self) {
        if !__vector_layout_tuple_string_404c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_string::__Cr_clear_c17e0((*this).__vec_);
            allocator_traits::<allocator_tuple_string>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_tuple_string_404c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_tuple_string_404c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_0e9d___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a2da0(this: *mut Self) {
        if !__vector_layout_e9a9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_0e9d::__Cr_clear_126d4((*this).__vec_);
            allocator_traits::<allocator<tuple_8356>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e9a9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e9a9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_0e9d::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_tuple_CopyableAny___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_49b1b(this: *mut Self) {
        if !__vector_layout_4751::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_tuple_CopyableAny::__Cr_clear_491b6((*this).__vec_);
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4751::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4751::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_tuple_CopyableAny::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_0429___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_008a3(this: *mut Self) {
        if !__vector_layout_f1e1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_0429::__Cr_clear_ad4c2((*this).__vec_);
            allocator_traits_f702::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f1e1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f1e1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_0429::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_b57b___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_88e54(this: *mut Self) {
        if !__vector_layout_57ab::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_b57b::__Cr_clear_72325((*this).__vec_);
            allocator_traits::<allocator<tuple_d73d>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_57ab::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_57ab::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_b57b::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_vector_i32_i32___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_fab98(this: *mut Self) {
        if !__vector_layout_6127::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_vector_i32_i32::__Cr_clear_e69e6((*this).__vec_);
            allocator_traits::<allocator<tuple_vector_i32_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6127::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6127::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_vector_i32_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_vector_Module___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_78981(this: *mut Self) {
        if !__vector_layout_8b74::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_vector_Module::__Cr_clear_facf2((*this).__vec_);
            allocator_traits_allocator_tuple_vector_Module::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8b74::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8b74::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_vector_Module::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_tuple_ModuleGraphSpec___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_843d0(this: *mut Self) {
        if !__vector_layout_1455::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_tuple_ModuleGraphSpec::__Cr_clear_51209((*this).__vec_);
            allocator_traits_allocator_tuple_ModuleGraphSpec::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_1455::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1455::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_tuple_ModuleGraphSpec::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_5a2f___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e47ad(this: *mut Self) {
        if !__vector_layout_644d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_5a2f::__Cr_clear_e21b6((*this).__vec_);
            allocator_traits::<allocator<tuple_WasmOpcode_ca5a>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_644d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_644d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_5a2f::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_MutexTestThread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_195b6(this: *mut Self) {
        if !__vector_layout_b95a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_MutexTestThread::__Cr_clear_f80a0((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_MutexTestThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b95a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b95a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_MutexTestThread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_DeserializeThread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_75f5e(this: *mut Self) {
        if !__vector_layout_fcff::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_DeserializeThread::__Cr_clear_75b26((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_DeserializeThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_fcff::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fcff::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_DeserializeThread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_MergeThread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3a84f(this: *mut Self) {
        if !__vector_layout_e2c5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_MergeThread::__Cr_clear_c46c8((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_MergeThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_e2c5::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e2c5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_MergeThread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CachedData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cd7d4(this: *mut Self) {
        if !__vector_layout_1b1b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CachedData::__Cr_clear_2760c((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_CachedData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_1b1b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1b1b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CachedData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ConsumeCodeCacheTask___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c1435(this: *mut Self) {
        if !__vector_layout_b51d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ConsumeCodeCacheTask::__Cr_clear_a32aa((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ConsumeCodeCacheTask>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b51d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b51d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ConsumeCodeCacheTask::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_e4cb___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_064ef(this: *mut Self) {
        if !__vector_layout_a4b5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_e4cb::__Cr_clear_abba9((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_ConcurrentAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a4b5::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a4b5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_e4cb::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_1b15___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3a382(this: *mut Self) {
        if !__vector_layout_f581::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_1b15::__Cr_clear_ae699((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_IdentityMapOnClientThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_f581::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f581::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_1b15::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_InfiniteLooperThread___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f7777(this: *mut Self) {
        if !__vector_layout_639c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_InfiniteLooperThread::__Cr_clear_dc6df((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_InfiniteLooperThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_639c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_639c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_InfiniteLooperThread::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_0051___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_99b03(this: *mut Self) {
        if !__vector_layout_a551::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_0051::__Cr_clear_f0125((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_9903>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a551::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a551::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_0051::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_8754___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_02071(this: *mut Self) {
        if !__vector_layout_ef12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_8754::__Cr_clear_a68b8((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SharedFixedArrayAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ef12::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ef12::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_8754::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_f940___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_11ae1(this: *mut Self) {
        if !__vector_layout_d07f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_f940::__Cr_clear_feec1((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_c5fa>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_d07f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_d07f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_f940::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_e6d1___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e81d5(this: *mut Self) {
        if !__vector_layout_3852::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_e6d1::__Cr_clear_1126e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SharedMapSpaceAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3852::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3852::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_e6d1::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_c4de___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_95c19(this: *mut Self) {
        if !__vector_layout_c4cb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_c4de::__Cr_clear_c2932((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_SharedOldSpaceAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_c4cb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_c4cb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_c4de::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_1232___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e657b(this: *mut Self) {
        if !__vector_layout_1ff6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_1232::__Cr_clear_9f87a((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_6b6d>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_1ff6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1ff6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_1232::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_f8b4___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ecf16(this: *mut Self) {
        if !__vector_layout_bf37::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_f8b4::__Cr_clear_a9e2a((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_c1d7>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_bf37::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_bf37::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_f8b4::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_1f53___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_05575(this: *mut Self) {
        if !__vector_layout_de2b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_1f53::__Cr_clear_dbd3a((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_b3bc>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_de2b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_de2b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_1f53::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_8ec1___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1f5a5(this: *mut Self) {
        if !__vector_layout_12f9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_8ec1::__Cr_clear_e5de8((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_TestingAssemblerBuffer>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_12f9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_12f9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_8ec1::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_2a20___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0aa96(this: *mut Self) {
        if !__vector_layout_3f16::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_2a20::__Cr_clear_0153e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_IsolateAllocatingThread>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3f16::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3f16::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_2a20::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_a57f___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d4ec7(this: *mut Self) {
        if !__vector_layout_8606::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_a57f::__Cr_clear_04709((*this).__vec_);
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_8606::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8606::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_a57f::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_27c8___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bc65f(this: *mut Self) {
        if !__vector_layout_3d20::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_27c8::__Cr_clear_c3e31((*this).__vec_);
            allocator_traits::<allocator<variant_CopyableAny_f486>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_3d20::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3d20::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_27c8::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_743c___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_73123(this: *mut Self) {
        if !__vector_layout_43a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_743c::__Cr_clear_bba98((*this).__vec_);
            allocator_traits::<allocator<variant_00fe>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_43a6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_43a6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_743c::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_6557___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_06e3f(this: *mut Self) {
        if !__vector_layout_6355::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_6557::__Cr_clear_2d529((*this).__vec_);
            allocator_traits::<allocator<variant_FunctionType_a37b>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_6355::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6355::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_6557::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_Value___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0f37c(this: *mut Self) {
        if !__vector_layout_vector_Value_3c1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_Value::__Cr_clear_123c8((*this).__vec_);
            allocator_traits::<allocator<__Cr_vector_Value_e452e>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_Value_3c1e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_Value_3c1e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_Value::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_bool___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9928a(this: *mut Self) {
        if !__vector_layout_vector_bool_8fdb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_bool::__Cr_clear_6021f((*this).__vec_);
            allocator_traits::<allocator<vector_bool>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_bool_8fdb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_bool_8fdb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_bool::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_SourceModuleSpec___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2562a(this: *mut Self) {
        if !__vector_layout_4341::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_SourceModuleSpec::__Cr_clear_f88bb((*this).__vec_);
            allocator_traits::<allocator<vector_SourceModuleSpec>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_4341::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4341::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_SourceModuleSpec::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_Module___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_fa9fb(this: *mut Self) {
        if !__vector_layout_vector_Module_a9f9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_Module::__Cr_clear_3625d((*this).__vec_);
            allocator_traits::<allocator<vector_Module>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_Module_a9f9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_Module_a9f9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_Module::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_RecursionGroup___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f6c06(this: *mut Self) {
        if !__vector_layout_2f73::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_RecursionGroup::__Cr_clear_0b613((*this).__vec_);
            allocator_traits::<allocator<vector_RecursionGroup>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_2f73::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_2f73::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_RecursionGroup::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_SubType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_ee829(this: *mut Self) {
        if !__vector_layout_vector_SubType_0da3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_SubType::__Cr_clear_17059((*this).__vec_);
            allocator_traits::<allocator<vector_SubType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_vector_SubType_0da3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_SubType_0da3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_SubType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Matcher_string_ref___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_946d9(this: *mut Self) {
        if !__vector_layout_b7d3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Matcher_string_ref::__Cr_clear_09836((*this).__vec_);
            allocator_traits::<allocator<Matcher_string_ref>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_b7d3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b7d3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Matcher_string_ref::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ModuleGraphSpec___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9c0c5(this: *mut Self) {
        if !__vector_layout_ModuleGraphSpec_d10f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ModuleGraphSpec::__Cr_clear_775cc((*this).__vec_);
            allocator_traits::<allocator<ModuleGraphSpec>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ModuleGraphSpec_d10f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ModuleGraphSpec_d10f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ModuleGraphSpec::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SourceModuleSpec___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_dc814(this: *mut Self) {
        if !__vector_layout_SourceModuleSpec_9c22::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SourceModuleSpec::__Cr_clear_9acea((*this).__vec_);
            allocator_traits::<allocator<SourceModuleSpec>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SourceModuleSpec_9c22::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SourceModuleSpec::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SnapshotSourceScopeData___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1c58c(this: *mut Self) {
        if !__vector_layout_a0bf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SnapshotSourceScopeData::__Cr_clear_ab720((*this).__vec_);
            allocator_traits::<allocator<SnapshotSourceScopeData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a0bf::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a0bf::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SnapshotSourceScopeData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_VariableDefinition___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_e8e78(this: *mut Self) {
        if !__vector_layout_91fb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_VariableDefinition::__Cr_clear_c3449((*this).__vec_);
            allocator_traits::<allocator<VariableDefinition>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_91fb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_91fb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_VariableDefinition::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_GoldenCase___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bacdc(this: *mut Self) {
        if !__vector_layout_GoldenCase_allocator_GoldenCase::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_GoldenCase::__Cr_clear_38511((*this).__vec_);
            allocator_traits::<allocator<GoldenCase>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_GoldenCase_allocator_GoldenCase::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_GoldenCase_allocator_GoldenCase::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_GoldenCase::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BreakPoint___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_50f44(this: *mut Self) {
        if !__vector_layout_BreakPoint_allocator_BreakPoint::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_BreakPoint::__Cr_clear_dfe77((*this).__vec_);
            allocator_traits::<allocator<BreakHandler_BreakPoint>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BreakPoint_allocator_BreakPoint::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BreakPoint_allocator_BreakPoint::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BreakPoint::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BreakpointValues___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bd10d(this: *mut Self) {
        if !__vector_layout_BreakpointValues_2879::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BreakpointValues::__Cr_clear_6aff6((*this).__vec_);
            allocator_traits::<allocator<CollectValuesBreakHandler_BreakpointValues>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_BreakpointValues_2879::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BreakpointValues_2879::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BreakpointValues::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DebugSideTableEntry___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_db814(this: *mut Self) {
        if !__vector_layout_2a6d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DebugSideTableEntry::__Cr_clear_22d53((*this).__vec_);
            allocator_traits::<allocator<DebugSideTableEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_2a6d::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_2a6d::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DebugSideTableEntry::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_FunctionType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_18486(this: *mut Self) {
        if !__vector_layout_FunctionType_0beb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_FunctionType::__Cr_clear_3cc10((*this).__vec_);
            allocator_traits::<allocator<FunctionType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_FunctionType_0beb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_FunctionType_0beb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_FunctionType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Module___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c53f8(this: *mut Self) {
        if !__vector_layout_Module_allocator_Module::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Module::__Cr_clear_72918((*this).__vec_);
            allocator_traits::<allocator<Module>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_Module_allocator_Module::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Module_allocator_Module::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Module::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_RecursionGroup___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a1ffe(this: *mut Self) {
        if !__vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_RecursionGroup::__Cr_clear_6c55a((*this).__vec_);
            allocator_traits::<allocator<RecursionGroup>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_RecursionGroup_f360::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_RecursionGroup::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_StructType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9a0e5(this: *mut Self) {
        if !__vector_layout_StructType_allocator_StructType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_StructType::__Cr_clear_125c0((*this).__vec_);
            allocator_traits::<allocator<StructType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_StructType_allocator_StructType::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_StructType_allocator_StructType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_StructType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SubType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3185d(this: *mut Self) {
        if !__vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SubType::__Cr_clear_0106d((*this).__vec_);
            allocator_traits::<allocator<SubType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SubType::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Value_e452e {
    #[inline]
    pub unsafe fn __Cr_dtor_7b13c(this: *mut Self) {
        __Cr_vector_Value___destroy_vector_8f960::__Cr_call_3b315(&mut __Cr_vector_Value___destroy_vector_8f960::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn ctor_vector_Value_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __Cr___vector_layout_Value_allocator_Value_6e8a4::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<Value>>::select_on_container_copy_construction(
                *__Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_Value_ptr_const_Value_ptr(
            this,
            __Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_Value_allocator_Value_6e8a4::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_Value(this: *mut Self, __il: initializer_list<Value>) {
        (*this).__layout_ = __Cr___vector_layout_Value_allocator_Value_6e8a4::new();
        Self::__init_with_size_const_Value_ptr_const_Value_ptr(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Value(this: *mut Self, __args: *mut Value) {
        let mut tx = __Cr_vector_Value__ConstructTransaction_84279::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<Value>>::construct_Value_Value_0(
            *__Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_Value_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const Value>,
        __x: *mut Value,
    ) -> __wrap_iter<*mut Value> {
        Self::emplace_Value(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_11a68(this: *mut Self) {
        Self::__base_destruct_at_end_Value_ptr(
            this,
            __Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_const_Value_ptr_const_Value_ptr(
        this: *mut Self,
        __first: *const Value,
        __last: *const Value,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_Value___destroy_vector_8f960>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_Value___destroy_vector_8f960>(
            &raw mut guard,
            __Cr_vector_Value___destroy_vector_8f960::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_Value_ptr_const_Value_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_Value___destroy_vector_8f960>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Value_ptr(this: *mut Self, __new_last: *mut Value) {
        let mut soon_to_be_end =
            __Cr___vector_layout_Value_allocator_Value_6e8a4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_Value_0(
                *__Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_Value_allocator_Value_6e8a4::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_Value_ptr_const_Value_ptr(
        this: *mut Self,
        __first: *const Value,
        __last: *const Value,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_Value__ConstructTransaction_84279::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_Value_a8a2(
            __Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_range_Value_ptr(
        this: *mut Self,
        __from_s: *mut Value,
        __from_e: *mut Value,
        __to: *mut Value,
    ) {
        let old_last = __Cr___vector_layout_Value_allocator_Value_6e8a4::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = __Cr_vector_Value__ConstructTransaction_84279::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<Value>>::construct_Value_Value_0(
                    *__Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Value_ptr_Value_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_Value(
        this: *mut Self,
        __position: __wrap_iter<*const Value>,
        __args: *mut Value,
    ) -> __wrap_iter<*mut Value> {
        let mut p = __Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Value>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __Cr___vector_layout_Value_allocator_Value_6e8a4::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_Value(this, __args);
            } else {
                rt::local!(tmp, __temp_value<Value>);
                __temp_value::<Value>::ctor_Value(
                    tmp,
                    __Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_Value_ptr(this, p, end, p.add(1));
                Json_op_assign_Value_ref_527df(p, __temp_value::<Value>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<Value>);
            __Cr___split_buffer_03b59::<Value>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(
                    p,
                    __Cr___vector_layout_Value_allocator_Value_6e8a4::__begin_ptr(&raw mut (*this).__layout_),
                ) as usize,
                *__Cr___vector_layout_Value_allocator_Value_6e8a4::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<Value>::emplace_back_Value(v, __args);
            p = __Cr___vector_layout_Value_allocator_Value_6e8a4::__relocate_with_pivot___split_buffer_Value_cf02_ref(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl __Cr_vector_TestCase_af2b2 {
    #[inline]
    pub unsafe fn __Cr_dtor_d6c0c(this: *mut Self) {
        __Cr_vector_TestCase___destroy_vector_29e7c::__Cr_call_4cb0d(
            &mut __Cr_vector_TestCase___destroy_vector_29e7c::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_TestCase_072d7(
        this: *mut Self,
        __il: initializer_list<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    ) {
        (*this).__layout_ = __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::new();
        Self::__init_with_size_9ca8(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_011b6(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TestCase_ptr_1ca46(
            this,
            __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9ca8(
        this: *mut Self,
        __first: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_TestCase___destroy_vector_29e7c>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_TestCase___destroy_vector_29e7c>(
            &raw mut guard,
            __Cr_vector_TestCase___destroy_vector_29e7c::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3b2c(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_TestCase___destroy_vector_29e7c>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TestCase_ptr_1ca46(
        this: *mut Self,
        __new_last: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>>::__Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_dd412(*__Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_3b2c(
        this: *mut Self,
        __first: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_TestCase__ConstructTransaction_eef75::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_dea6(
            __Cr___vector_layout_TestCase_allocator_TestCase_4c2ca::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_TestCase_dd348 {
    #[inline]
    pub unsafe fn __Cr_dtor_51384(this: *mut Self) {
        __Cr_vector_TestCase___destroy_vector_e8d2e::__Cr_call_ded9b(
            &mut __Cr_vector_TestCase___destroy_vector_e8d2e::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_TestCase_876d6(
        this: *mut Self,
        __il: initializer_list<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    ) {
        (*this).__layout_ = __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::new();
        Self::__init_with_size_8b47(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_6dc22(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TestCase_ptr_1609f(
            this,
            __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_8b47(
        this: *mut Self,
        __first: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_TestCase___destroy_vector_e8d2e>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_TestCase___destroy_vector_e8d2e>(
            &raw mut guard,
            __Cr_vector_TestCase___destroy_vector_e8d2e::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_e38c(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_TestCase___destroy_vector_e8d2e>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TestCase_ptr_1609f(
        this: *mut Self,
        __new_last: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_11f59(*__Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_e38c(
        this: *mut Self,
        __first: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_TestCase__ConstructTransaction_bc7a2::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_10cf(
            __Cr___vector_layout_TestCase_allocator_TestCase_5cd98::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_TestCase_a292e {
    #[inline]
    pub unsafe fn __Cr_dtor_f51cd(this: *mut Self) {
        __Cr_vector_TestCase___destroy_vector_a8df2::__Cr_call_fa20e(
            &mut __Cr_vector_TestCase___destroy_vector_a8df2::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_TestCase_2ac86(
        this: *mut Self,
        __il: initializer_list<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    ) {
        (*this).__layout_ = __Cr___vector_layout_TestCase_allocator_TestCase_64e17::new();
        Self::__init_with_size_8d24(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_05f99(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TestCase_ptr_492ec(
            this,
            __Cr___vector_layout_TestCase_allocator_TestCase_64e17::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_8d24(
        this: *mut Self,
        __first: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_TestCase___destroy_vector_a8df2>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_TestCase___destroy_vector_a8df2>(
            &raw mut guard,
            __Cr_vector_TestCase___destroy_vector_a8df2::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3c85(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_TestCase___destroy_vector_a8df2>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TestCase_ptr_492ec(
        this: *mut Self,
        __new_last: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_TestCase_allocator_TestCase_64e17::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>>::__Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_60044(*__Cr___vector_layout_TestCase_allocator_TestCase_64e17::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_TestCase_allocator_TestCase_64e17::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_3c85(
        this: *mut Self,
        __first: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_TestCase__ConstructTransaction_9ce65::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_2378(
            __Cr___vector_layout_TestCase_allocator_TestCase_64e17::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_TestCase_9bb8e {
    #[inline]
    pub unsafe fn __Cr_dtor_e1145(this: *mut Self) {
        __Cr_vector_TestCase___destroy_vector_4914d::__Cr_call_00a9b(
            &mut __Cr_vector_TestCase___destroy_vector_4914d::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_TestCase_898ce(
        this: *mut Self,
        __il: initializer_list<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    ) {
        (*this).__layout_ = __Cr___vector_layout_TestCase_allocator_TestCase_69eda::new();
        Self::__init_with_size_ffd5(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_523b5(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TestCase_ptr_e6159(
            this,
            __Cr___vector_layout_TestCase_allocator_TestCase_69eda::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_ffd5(
        this: *mut Self,
        __first: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<__Cr_vector_TestCase___destroy_vector_4914d>);
        __Cr___make_exception_guard_T_135_366b1::<__Cr_vector_TestCase___destroy_vector_4914d>(
            &raw mut guard,
            __Cr_vector_TestCase___destroy_vector_4914d::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_0198(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<__Cr_vector_TestCase___destroy_vector_4914d>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TestCase_ptr_e6159(
        this: *mut Self,
        __new_last: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_TestCase_allocator_TestCase_69eda::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>>::__Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_c4d63(*__Cr___vector_layout_TestCase_allocator_TestCase_69eda::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_TestCase_allocator_TestCase_69eda::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_0198(
        this: *mut Self,
        __first: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __last: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_TestCase__ConstructTransaction_14ec2::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_67f7(
            __Cr___vector_layout_TestCase_allocator_TestCase_69eda::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_UnrecognizedFlag {
    #[inline]
    pub unsafe fn __Cr_dtor_f9d21(this: *mut Self) {
        vector_UnrecognizedFlag___destroy_vector::__Cr_call_7ad79(&mut vector_UnrecognizedFlag___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_bb9dc(this: *mut Self) {
        Self::__base_destruct_at_end_UnrecognizedFlag_ptr(
            this,
            __vector_layout_UnrecognizedFlag_d747::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_UnrecognizedFlag_ptr(this: *mut Self, __new_last: *mut UnrecognizedFlag) {
        let mut soon_to_be_end = __vector_layout_UnrecognizedFlag_d747::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<UnrecognizedFlag>>::destroy_UnrecognizedFlag_0(
                *__vector_layout_UnrecognizedFlag_d747::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_UnrecognizedFlag_d747::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl __Cr_vector_Block_04348 {
    #[inline]
    pub unsafe fn __Cr_dtor_ea549(this: *mut Self) {
        __Cr_vector_Block___destroy_vector_2ace4::__Cr_call_59e58(&mut __Cr_vector_Block___destroy_vector_2ace4::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_2bc6c(this: *mut Self) {
        Self::__base_destruct_at_end_Block_ptr(
            this,
            __Cr___vector_layout_Block_allocator_Block_d7422::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Block_ptr(this: *mut Self, __new_last: *mut Block) {
        let mut soon_to_be_end =
            __Cr___vector_layout_Block_allocator_Block_d7422::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Block>>::destroy_Block_0(
                *__Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_Block_allocator_Block_d7422::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_e94e0(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<Block>);
            __Cr___split_buffer_03b59::<Block>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_Block_allocator_Block_d7422::__relocate___split_buffer_Block_09be_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize(this: *mut Self, __args: *mut usize) -> *mut Block {
        rt::local!(v, __Cr___split_buffer_03b59<Block>);
        __Cr___split_buffer_03b59::<Block>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d011::end(v as *mut __split_buffer_size_layout_d011);
        allocator_traits::<allocator<Block>>::construct_Block_usize_0(
            *__Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d011::__set_sentinel(v as *mut __split_buffer_size_layout_d011, end);
        __Cr___vector_layout_Block_allocator_Block_d7422::__relocate___split_buffer_Block_09be_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize(this: *mut Self, __args: *mut usize) -> *mut Block {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Block>>::construct_Block_usize_0(
                *__Cr___vector_layout_Block_allocator_Block_d7422::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_Block_allocator_Block_d7422::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __Cr___vector_layout_Block_allocator_Block_d7422::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize(this, __args);
        }
        __Cr___vector_layout_Block_allocator_Block_d7422::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_cd636(this: *mut Self) {
        vector_CopyableAny___destroy_vector::__Cr_call_0e34a(&mut vector_CopyableAny___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_CopyableAny_ef50::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<CopyableAny>,
        >::select_on_container_copy_construction(
            *__vector_layout_CopyableAny_ef50::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_3e8d(
            this,
            __vector_layout_CopyableAny_ef50::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_CopyableAny_ef50::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_CopyableAny_ref(this: *mut Self, __x: *mut CopyableAny) {
        Self::emplace_back_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn insert_5ae3(
        this: *mut Self,
        __position: __wrap_iter<*const CopyableAny>,
        __first: __wrap_iter<*const CopyableAny>,
        __last: __wrap_iter<*const CopyableAny>,
    ) -> __wrap_iter<*mut CopyableAny> {
        Self::__insert_with_size_7301(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<CopyableAny>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_5c030(this: *mut Self) {
        Self::__base_destruct_at_end_CopyableAny_ptr(
            this,
            __vector_layout_CopyableAny_ef50::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_3e8d(
        this: *mut Self,
        __first: *const CopyableAny,
        __last: *const CopyableAny,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_effe(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_4dfe(
        this: *mut Self,
        __first: __wrap_iter<*const CopyableAny>,
        __n: isize,
        __position: *mut CopyableAny,
    ) {
        __copy_n_cd0a(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_CopyableAny_ptr(this: *mut Self, __new_last: *mut CopyableAny) {
        let mut soon_to_be_end = __vector_layout_CopyableAny_ef50::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CopyableAny>>::destroy_CopyableAny_ptr(
                *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_CopyableAny_ef50::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_effe(
        this: *mut Self,
        __first: *const CopyableAny,
        __last: *const CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_13f2(
            __vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_40b8(
        this: *mut Self,
        __first: __wrap_iter<*const CopyableAny>,
        __last: __wrap_iter<*const CopyableAny>,
        __n: usize,
    ) {
        let mut tx = vector_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_9e25(
            __vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_318f2(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<CopyableAny>);
            __Cr___split_buffer_03b59::<CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_CopyableAny_ef50::__relocate___split_buffer_CopyableAny_08cf_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<CopyableAny>);
        __Cr___split_buffer_03b59::<CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_833f::end(v as *mut __split_buffer_size_layout_833f);
        allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
            *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_833f::__set_sentinel(v as *mut __split_buffer_size_layout_833f, end);
        __vector_layout_CopyableAny_ef50::__relocate___split_buffer_CopyableAny_08cf_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_CopyableAny(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
                *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CopyableAny_ef50::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_CopyableAny_ef50::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_CopyableAny(this, __args);
        }
        __vector_layout_CopyableAny_ef50::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_CopyableAny_ptr(
        this: *mut Self,
        __from_s: *mut CopyableAny,
        __from_e: *mut CopyableAny,
        __to: *mut CopyableAny,
    ) {
        let old_last = __vector_layout_CopyableAny_ef50::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_7eac5(
                    *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_CopyableAny_ptr_CopyableAny_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_7301(
        this: *mut Self,
        __position: __wrap_iter<*const CopyableAny>,
        __first: __wrap_iter<*const CopyableAny>,
        __last: __wrap_iter<*const CopyableAny>,
        __n: isize,
    ) -> __wrap_iter<*mut CopyableAny> {
        let mut p = __vector_layout_CopyableAny_ef50::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<CopyableAny>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_CopyableAny_ef50::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_CopyableAny_ef50::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<CopyableAny>(__first, dx);
                    Self::__construct_at_end_40b8(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_CopyableAny_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_4dfe(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_CopyableAny_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_4dfe(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<CopyableAny>);
                __Cr___split_buffer_03b59::<CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_CopyableAny_ef50::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_CopyableAny_ef50::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<CopyableAny>::__construct_at_end_with_size_f0ba(v, __first, __n as usize);
                p = __vector_layout_CopyableAny_ef50::__relocate_with_pivot___split_buffer_CopyableAny_08cf_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_FilePathAndData {
    #[inline]
    pub unsafe fn __Cr_dtor_223f6(this: *mut Self) {
        vector_FilePathAndData___destroy_vector::__Cr_call_f3485(&mut vector_FilePathAndData___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_FilePathAndData_ref(this: *mut Self, __x: *mut FilePathAndData) {
        Self::emplace_back_FilePathAndData(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a6774(this: *mut Self) {
        Self::__base_destruct_at_end_FilePathAndData_ptr(
            this,
            __vector_layout_FilePathAndData_c6a3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_FilePathAndData_ptr(this: *mut Self, __new_last: *mut FilePathAndData) {
        let mut soon_to_be_end = __vector_layout_FilePathAndData_c6a3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<FilePathAndData>>::destroy_FilePathAndData_0(
                *__vector_layout_FilePathAndData_c6a3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_FilePathAndData_c6a3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_FilePathAndData(
        this: *mut Self,
        __args: *mut FilePathAndData,
    ) -> *mut FilePathAndData {
        rt::local!(v, __Cr___split_buffer_03b59<FilePathAndData>);
        __Cr___split_buffer_03b59::<FilePathAndData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_FilePathAndData_c6a3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_59b6::end(v as *mut __split_buffer_size_layout_59b6);
        allocator_traits::<allocator<FilePathAndData>>::construct_FilePathAndData_50db(
            *__vector_layout_FilePathAndData_c6a3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_59b6::__set_sentinel(v as *mut __split_buffer_size_layout_59b6, end);
        __vector_layout_FilePathAndData_c6a3::__relocate___split_buffer_FilePathAndData_255e_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_FilePathAndData(this: *mut Self, __args: *mut FilePathAndData) -> *mut FilePathAndData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<FilePathAndData>>::construct_FilePathAndData_50db(
                *__vector_layout_FilePathAndData_c6a3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_FilePathAndData_c6a3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_FilePathAndData_c6a3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_FilePathAndData(this, __args);
        }
        __vector_layout_FilePathAndData_c6a3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Input {
    #[inline]
    pub unsafe fn __Cr_dtor_b41c1(this: *mut Self) {
        vector_Input___destroy_vector::__Cr_call_4423a(&mut vector_Input___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Input_ref(this: *mut Self, __x: *mut FuzzTestFuzzerImpl_Input) {
        Self::emplace_back_Input(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_64f57(this: *mut Self) {
        Self::__base_destruct_at_end_Input_ptr(
            this,
            __vector_layout_Input_allocator_Input::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Input_ptr(this: *mut Self, __new_last: *mut FuzzTestFuzzerImpl_Input) {
        let mut soon_to_be_end = __vector_layout_Input_allocator_Input::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::destroy_Input_0(
                *__vector_layout_Input_allocator_Input::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Input_allocator_Input::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Input(
        this: *mut Self,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) -> *mut FuzzTestFuzzerImpl_Input {
        rt::local!(v, __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input>);
        __Cr___split_buffer_03b59::<FuzzTestFuzzerImpl_Input>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Input_allocator_Input::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8913::end(v as *mut __split_buffer_size_layout_8913);
        allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::construct_Input_Input_0(
            *__vector_layout_Input_allocator_Input::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8913::__set_sentinel(v as *mut __split_buffer_size_layout_8913, end);
        __vector_layout_Input_allocator_Input::__relocate___split_buffer_Input_b841_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Input(
        this: *mut Self,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) -> *mut FuzzTestFuzzerImpl_Input {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::construct_Input_Input_0(
                *__vector_layout_Input_allocator_Input::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Input_allocator_Input::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Input_allocator_Input::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Input(this, __args);
        }
        __vector_layout_Input_allocator_Input::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_State {
    #[inline]
    pub unsafe fn __Cr_dtor_202cd(this: *mut Self) {
        vector_State___destroy_vector::__Cr_call_92c58(&mut vector_State___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_State_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_State_allocator_State::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<RegexpDFA_State>>::select_on_container_copy_construction(
                *__vector_layout_State_allocator_State::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_State_ptr_const_State_ptr(
            this,
            __vector_layout_State_allocator_State::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_State_allocator_State::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b2ab9(this: *mut Self) {
        Self::__base_destruct_at_end_State_ptr(
            this,
            __vector_layout_State_allocator_State::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_const_State_ptr_const_State_ptr(
        this: *mut Self,
        __first: *const RegexpDFA_State,
        __last: *const RegexpDFA_State,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_State___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_State___destroy_vector>(
            &raw mut guard,
            vector_State___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_const_State_ptr_const_State_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_State___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_State_ptr(this: *mut Self, __new_last: *mut RegexpDFA_State) {
        Self::__base_destruct_at_end_State_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_State_ptr(this: *mut Self, __new_last: *mut RegexpDFA_State) {
        let mut soon_to_be_end = __vector_layout_State_allocator_State::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<RegexpDFA_State>>::destroy_State_0(
                *__vector_layout_State_allocator_State::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_State_allocator_State::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_1cf7e(this: *mut Self, __n: usize) {
        let mut tx = vector_State__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const RegexpDFA_State != new_end {
            allocator_traits::<allocator<RegexpDFA_State>>::construct_State_0(
                *__vector_layout_State_allocator_State::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_State_ptr_const_State_ptr(
        this: *mut Self,
        __first: *const RegexpDFA_State,
        __last: *const RegexpDFA_State,
        __n: usize,
    ) {
        let mut tx = vector_State__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_State_e853(
            __vector_layout_State_allocator_State::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_ce266(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_1cf7e(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<RegexpDFA_State>);
                __Cr___split_buffer_03b59::<RegexpDFA_State>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_State_allocator_State::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<RegexpDFA_State>::__Cr___construct_at_end_usize_e7905(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_State_allocator_State::__relocate___split_buffer_State_b0d2_ref(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_State_ptr(
                this,
                __vector_layout_State_allocator_State::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_StateTransition {
    #[inline]
    pub unsafe fn __Cr_dtor_ab239(this: *mut Self) {
        vector_StateTransition___destroy_vector::__Cr_call_07101(&mut vector_StateTransition___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn ctor_vector_StateTransition_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_StateTransition_41f1::__Cr_new_T_3ed6f(allocator_traits::<
                allocator<RegexpDFA_State_StateTransition>,
            >::select_on_container_copy_construction(
                *__vector_layout_StateTransition_41f1::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_d034(
            this,
            __vector_layout_StateTransition_41f1::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_StateTransition_41f1::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_StateTransition_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_StateTransition_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_StateTransition_ref(this: *mut Self, __x: *mut RegexpDFA_State_StateTransition) {
        Self::emplace_back_StateTransition(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a7e29(this: *mut Self) {
        Self::__base_destruct_at_end_StateTransition_ptr(
            this,
            __vector_layout_StateTransition_41f1::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_d034(
        this: *mut Self,
        __first: *const RegexpDFA_State_StateTransition,
        __last: *const RegexpDFA_State_StateTransition,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_StateTransition___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_StateTransition___destroy_vector>(
            &raw mut guard,
            vector_StateTransition___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_4d37(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_StateTransition___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_StateTransition_ptr(
        this: *mut Self,
        __new_last: *mut RegexpDFA_State_StateTransition,
    ) {
        let mut soon_to_be_end = __vector_layout_StateTransition_41f1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::destroy_StateTransition_0(
                *__vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_StateTransition_41f1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_98c1f(this: *mut Self) {
        if !__vector_layout_StateTransition_41f1::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_a7e29(this);
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_StateTransition_41f1::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_StateTransition_41f1::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_4d37(
        this: *mut Self,
        __first: *const RegexpDFA_State_StateTransition,
        __last: *const RegexpDFA_State_StateTransition,
        __n: usize,
    ) {
        let mut tx = vector_StateTransition__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_c043(
            __vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_StateTransition_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_98c1f(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_StateTransition_41f1::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_StateTransition(
        this: *mut Self,
        __args: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        rt::local!(v, __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition>);
        __Cr___split_buffer_03b59::<RegexpDFA_State_StateTransition>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e6d6::end(v as *mut __split_buffer_size_layout_e6d6);
        allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::construct_StateTransition_65ad(
            *__vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e6d6::__set_sentinel(v as *mut __split_buffer_size_layout_e6d6, end);
        __vector_layout_StateTransition_41f1::__relocate___split_buffer_StateTransition_0fd4_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_StateTransition(
        this: *mut Self,
        __args: *mut RegexpDFA_State_StateTransition,
    ) -> *mut RegexpDFA_State_StateTransition {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::construct_StateTransition_65ad(
                *__vector_layout_StateTransition_41f1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_StateTransition_41f1::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_StateTransition_41f1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_StateTransition(this, __args);
        }
        __vector_layout_StateTransition_41f1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ASTNode {
    #[inline]
    pub unsafe fn __Cr_dtor_630ca(this: *mut Self) {
        vector_ASTNode___destroy_vector::__Cr_call_e9c41(&mut vector_ASTNode___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_ASTNode_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_ASTNode_allocator_ASTNode::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<ASTNode>>::select_on_container_copy_construction(
                *__vector_layout_ASTNode_allocator_ASTNode::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_814c(
            this,
            __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_ASTNode_allocator_ASTNode::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_ASTNode(this: *mut Self, __il: initializer_list<ASTNode>) {
        (*this).__layout_ = __vector_layout_ASTNode_allocator_ASTNode::new();
        Self::__init_with_size_814c(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_ASTNode_ref_87b92(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_ASTNode_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn assign_const_ASTNode_ptr_0(this: *mut Self, __first: *const ASTNode, __last: *const ASTNode) {
        Self::__assign_with_size_cfdb(this, __first, __last, __Cr_distance_T_T_73_8171f::<ASTNode>(__first, __last));
    }

    #[inline]
    pub unsafe fn __Cr_push_back_ASTNode_ref_5f870(this: *mut Self, __x: *const ASTNode) {
        Self::emplace_back_ASTNode_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_ASTNode_ref_0d26c(this: *mut Self, __x: *mut ASTNode) {
        Self::emplace_back_ASTNode(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e997d(this: *mut Self) {
        Self::__base_destruct_at_end_ASTNode_ptr(
            this,
            __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_814c(this: *mut Self, __first: *const ASTNode, __last: *const ASTNode, __n: usize) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ASTNode___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ASTNode___destroy_vector>(
            &raw mut guard,
            vector_ASTNode___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3dfa(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_ASTNode___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ASTNode_ptr(this: *mut Self, __new_last: *mut ASTNode) {
        Self::__base_destruct_at_end_ASTNode_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ASTNode_ptr(this: *mut Self, __new_last: *mut ASTNode) {
        let mut soon_to_be_end = __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ASTNode>>::destroy_ASTNode_0(
                *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ASTNode_allocator_ASTNode::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_ef9b6(this: *mut Self) {
        if !__vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_e997d(this);
            allocator_traits::<allocator<ASTNode>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_ASTNode_allocator_ASTNode::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_3dfa(
        this: *mut Self,
        __first: *const ASTNode,
        __last: *const ASTNode,
        __n: usize,
    ) {
        let mut tx = vector_ASTNode__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8f49(
            __vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_ASTNode_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_ef9b6(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_ASTNode_allocator_ASTNode::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_ASTNode_ref_fe7b0(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_ASTNode_ptr_0(
                this,
                __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_ASTNode_allocator_ASTNode::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_cfdb(
        this: *mut Self,
        __first: *const ASTNode,
        __last: *const ASTNode,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_93af(
                    __first,
                    size as isize,
                    __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_3dfa(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_d04e(
                    __first,
                    __last,
                    __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end_ASTNode_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_ef9b6(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__construct_at_end_3dfa(this, __first, __last, new_size);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_45ae6(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<ASTNode>);
            __Cr___split_buffer_03b59::<ASTNode>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_ASTNode_allocator_ASTNode::__relocate___split_buffer_ASTNode_503d_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ASTNode_ref(this: *mut Self, __args: *const ASTNode) -> *mut ASTNode {
        rt::local!(v, __Cr___split_buffer_03b59<ASTNode>);
        __Cr___split_buffer_03b59::<ASTNode>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3a03::end(v as *mut __split_buffer_size_layout_3a03);
        allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_ref_0(
            *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3a03::__set_sentinel(v as *mut __split_buffer_size_layout_3a03, end);
        __vector_layout_ASTNode_allocator_ASTNode::__relocate___split_buffer_ASTNode_503d_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ASTNode(this: *mut Self, __args: *mut ASTNode) -> *mut ASTNode {
        rt::local!(v, __Cr___split_buffer_03b59<ASTNode>);
        __Cr___split_buffer_03b59::<ASTNode>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3a03::end(v as *mut __split_buffer_size_layout_3a03);
        allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_0(
            *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3a03::__set_sentinel(v as *mut __split_buffer_size_layout_3a03, end);
        __vector_layout_ASTNode_allocator_ASTNode::__relocate___split_buffer_ASTNode_503d_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ASTNode_ref(this: *mut Self, __args: *const ASTNode) -> *mut ASTNode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_ref_0(
                *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ASTNode_allocator_ASTNode::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ASTNode_ref(this, __args);
        }
        __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ASTNode(this: *mut Self, __args: *mut ASTNode) -> *mut ASTNode {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ASTNode>>::construct_ASTNode_ASTNode_0(
                *__vector_layout_ASTNode_allocator_ASTNode::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ASTNode_allocator_ASTNode::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ASTNode(this, __args);
        }
        __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn erase___wrap_iter_const_ASTNode_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const ASTNode>,
    ) -> __wrap_iter<*mut ASTNode> {
        rt::check!(!op_eq_194::<ASTNode>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<ASTNode>(__position, Self::cbegin(this));
        let p = __vector_layout_ASTNode_allocator_ASTNode::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end_ASTNode_ptr(
            this,
            move__ASTNode_ptr_ASTNode_ptr(
                p.add(1),
                __vector_layout_ASTNode_allocator_ASTNode::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_IRObject {
    #[inline]
    pub unsafe fn __Cr_dtor_d0921(this: *mut Self) {
        vector_IRObject___destroy_vector::__Cr_call_b5902(&mut vector_IRObject___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_IRObject_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_IRObject_allocator_IRObject::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<IRObject>>::select_on_container_copy_construction(
                *__vector_layout_IRObject_allocator_IRObject::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_a1b8(
            this,
            __vector_layout_IRObject_allocator_IRObject::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_IRObject_allocator_IRObject::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_IRObject_ref(this: *mut Self, __x: *mut IRObject) {
        Self::emplace_back_IRObject(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a774d(this: *mut Self) {
        Self::__base_destruct_at_end_IRObject_ptr(
            this,
            __vector_layout_IRObject_allocator_IRObject::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_a1b8(
        this: *mut Self,
        __first: *const IRObject,
        __last: *const IRObject,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_IRObject___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_IRObject___destroy_vector>(
            &raw mut guard,
            vector_IRObject___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_0ca7(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_IRObject___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_IRObject_ptr(this: *mut Self, __new_last: *mut IRObject) {
        let mut soon_to_be_end = __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<IRObject>>::destroy_IRObject_0(
                *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_IRObject_allocator_IRObject::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_0ca7(
        this: *mut Self,
        __first: *const IRObject,
        __last: *const IRObject,
        __n: usize,
    ) {
        let mut tx = vector_IRObject__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ee90(
            __vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_583e9(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<IRObject>);
            __Cr___split_buffer_03b59::<IRObject>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_IRObject_allocator_IRObject::__relocate___split_buffer_IRObject_4bea_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_9d0e5(this: *mut Self) -> *mut IRObject {
        rt::local!(v, __Cr___split_buffer_03b59<IRObject>);
        __Cr___split_buffer_03b59::<IRObject>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cb77::end(v as *mut __split_buffer_size_layout_cb77);
        allocator_traits::<allocator<IRObject>>::construct_IRObject_0(
            *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_cb77::__set_sentinel(v as *mut __split_buffer_size_layout_cb77, end);
        __vector_layout_IRObject_allocator_IRObject::__relocate___split_buffer_IRObject_4bea_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_IRObject_ref(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        rt::local!(v, __Cr___split_buffer_03b59<IRObject>);
        __Cr___split_buffer_03b59::<IRObject>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cb77::end(v as *mut __split_buffer_size_layout_cb77);
        allocator_traits::<allocator<IRObject>>::__Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_c2f29(*__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_cb77::__set_sentinel(v as *mut __split_buffer_size_layout_cb77, end);
        __vector_layout_IRObject_allocator_IRObject::__relocate___split_buffer_IRObject_4bea_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_IRObject(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        rt::local!(v, __Cr___split_buffer_03b59<IRObject>);
        __Cr___split_buffer_03b59::<IRObject>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cb77::end(v as *mut __split_buffer_size_layout_cb77);
        allocator_traits::<allocator<IRObject>>::construct_IRObject_IRObject_0(
            *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_cb77::__set_sentinel(v as *mut __split_buffer_size_layout_cb77, end);
        __vector_layout_IRObject_allocator_IRObject::__relocate___split_buffer_IRObject_4bea_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_430f3(this: *mut Self) -> *mut IRObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<IRObject>>::construct_IRObject_0(
                *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
                __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_IRObject_allocator_IRObject::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_9d0e5(this);
        }
        __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_IRObject_ref(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<IRObject>>::__Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_c2f29(*__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_), __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_IRObject_allocator_IRObject::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_IRObject_ref(this, __args);
        }
        __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_IRObject(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<IRObject>>::construct_IRObject_IRObject_0(
                *__vector_layout_IRObject_allocator_IRObject::__alloc(&raw mut (*this).__layout_),
                __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_IRObject_allocator_IRObject::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_IRObject(this, __args);
        }
        __vector_layout_IRObject_allocator_IRObject::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Frame {
    #[inline]
    pub unsafe fn __Cr_dtor_30b72(this: *mut Self) {
        vector_Frame___destroy_vector::__Cr_call_5c754(&mut vector_Frame___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_b8944(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<Frame>>::destroy_Frame_0(
            *__vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*this).__layout_),
            __vector_layout_Frame_allocator_Frame::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_Frame_allocator_Frame::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0184e(this: *mut Self) {
        Self::__base_destruct_at_end_Frame_ptr(
            this,
            __vector_layout_Frame_allocator_Frame::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Frame_ptr(this: *mut Self, __new_last: *mut Frame) {
        let mut soon_to_be_end = __vector_layout_Frame_allocator_Frame::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Frame>>::destroy_Frame_0(
                *__vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Frame_allocator_Frame::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Regexp_ptr_ptr_ref_i32_ref(
        this: *mut Self,
        __args: *mut *mut *mut Regexp,
        __args_2: *mut i32,
    ) -> *mut Frame {
        rt::local!(v, __Cr___split_buffer_03b59<Frame>);
        __Cr___split_buffer_03b59::<Frame>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7c22::end(v as *mut __split_buffer_size_layout_7c22);
        allocator_traits::<allocator<Frame>>::construct_Frame_cadf(
            *__vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_7c22::__set_sentinel(v as *mut __split_buffer_size_layout_7c22, end);
        __vector_layout_Frame_allocator_Frame::__relocate___split_buffer_Frame_18f5_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Regexp_ptr_ptr_ref_i32_ref(
        this: *mut Self,
        __args: *mut *mut *mut Regexp,
        __args_2: *mut i32,
    ) -> *mut Frame {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Frame>>::construct_Frame_cadf(
                *__vector_layout_Frame_allocator_Frame::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Frame_allocator_Frame::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_Frame_allocator_Frame::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Regexp_ptr_ptr_ref_i32_ref(this, __args, __args_2);
        }
        __vector_layout_Frame_allocator_Frame::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_Entry_53c04 {
    #[inline]
    pub unsafe fn __Cr_dtor_29c4d(this: *mut Self) {
        __Cr_vector_Entry___destroy_vector_47bc2::__Cr_call_fa82a(&mut __Cr_vector_Entry___destroy_vector_47bc2::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_68f42(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Entry_ptr_34dbc(
            this,
            __Cr___vector_layout_Entry_allocator_Entry_b2dff::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Entry_ptr(this: *mut Self, __new_last: *mut PrefilterTree_Entry) {
        Self::__Cr___base_destruct_at_end_Entry_ptr_34dbc(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Entry_ptr_34dbc(this: *mut Self, __new_last: *mut PrefilterTree_Entry) {
        let mut soon_to_be_end =
            __Cr___vector_layout_Entry_allocator_Entry_b2dff::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_d2edb(*__Cr___vector_layout_Entry_allocator_Entry_b2dff::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_Entry_allocator_Entry_b2dff::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f870c(this: *mut Self, __n: usize) {
        let mut tx = __Cr_vector_Entry__ConstructTransaction_116a2::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const PrefilterTree_Entry != new_end {
            allocator_traits::<allocator<PrefilterTree_Entry>>::construct_Entry_0(
                *__Cr___vector_layout_Entry_allocator_Entry_b2dff::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_09ebd(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_f870c(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<PrefilterTree_Entry>);
                __Cr___split_buffer_03b59::<PrefilterTree_Entry>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__Cr___vector_layout_Entry_allocator_Entry_b2dff::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<PrefilterTree_Entry>::__Cr___construct_at_end_usize_23271(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __Cr___vector_layout_Entry_allocator_Entry_b2dff::__relocate___split_buffer_Entry_ca08_ref(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_Entry_ptr(
                this,
                __Cr___vector_layout_Entry_allocator_Entry_b2dff::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_list_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_aad1e(this: *mut Self) {
        vector_list_CopyableAny___destroy_vector::__Cr_call_70e1d(&mut vector_list_CopyableAny___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn ctor_vector_list_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_list_CopyableAny_fc8e::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<list_CopyableAny>>::select_on_container_copy_construction(
                *__vector_layout_list_CopyableAny_fc8e::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_8afc(
            this,
            __vector_layout_list_CopyableAny_fc8e::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_list_CopyableAny_fc8e::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_list_CopyableAny_ref(this: *mut Self, __x: *mut list_CopyableAny) {
        Self::emplace_back_list_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_19e4e(this: *mut Self) {
        Self::__base_destruct_at_end_list_CopyableAny_ptr(
            this,
            __vector_layout_list_CopyableAny_fc8e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_8afc(
        this: *mut Self,
        __first: *const list_CopyableAny,
        __last: *const list_CopyableAny,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_list_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_list_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_list_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_7a81(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_list_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list_CopyableAny_ptr(this: *mut Self, __new_last: *mut list_CopyableAny) {
        let mut soon_to_be_end = __vector_layout_list_CopyableAny_fc8e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<list_CopyableAny>>::destroy_list_CopyableAny_0(
                *__vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_list_CopyableAny_fc8e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_7a81(
        this: *mut Self,
        __first: *const list_CopyableAny,
        __last: *const list_CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_list_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0126(
            __vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_d5a90(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<list_CopyableAny>);
            __Cr___split_buffer_03b59::<list_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_list_CopyableAny_fc8e::__relocate___split_buffer_list_CopyableAny_2ca6_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_list_CopyableAny(
        this: *mut Self,
        __args: *mut list_CopyableAny,
    ) -> *mut list_CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<list_CopyableAny>);
        __Cr___split_buffer_03b59::<list_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_37cc::end(v as *mut __split_buffer_size_layout_37cc);
        allocator_traits::<allocator<list_CopyableAny>>::__Cr_construct_T_T_T_361_71571(
            *__vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_37cc::__set_sentinel(v as *mut __split_buffer_size_layout_37cc, end);
        __vector_layout_list_CopyableAny_fc8e::__relocate___split_buffer_list_CopyableAny_2ca6_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_list_CopyableAny(
        this: *mut Self,
        __args: *mut list_CopyableAny,
    ) -> *mut list_CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list_CopyableAny>>::__Cr_construct_T_T_T_361_71571(
                *__vector_layout_list_CopyableAny_fc8e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_list_CopyableAny_fc8e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_list_CopyableAny_fc8e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_list_CopyableAny(this, __args);
        }
        __vector_layout_list_CopyableAny_fc8e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_e717 {
    #[inline]
    pub unsafe fn __Cr_dtor_b058a(this: *mut Self) {
        vector_e717___destroy_vector::__Cr_call_27578(&mut vector_e717___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_e717_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_d141::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<list_6dd3>>::select_on_container_copy_construction(
                *__vector_layout_d141::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_0a45(
            this,
            __vector_layout_d141::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_d141::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_list_6dd3_ref(this: *mut Self, __x: *mut list_6dd3) { Self::emplace_back_1eb5(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_1806d(this: *mut Self) {
        Self::__base_destruct_at_end_list_6dd3_ptr(this, __vector_layout_d141::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __init_with_size_0a45(
        this: *mut Self,
        __first: *const list_6dd3,
        __last: *const list_6dd3,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_e717___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_e717___destroy_vector>(
            &raw mut guard,
            vector_e717___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_cd60(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_e717___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list_6dd3_ptr(this: *mut Self, __new_last: *mut list_6dd3) {
        let mut soon_to_be_end = __vector_layout_d141::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<list_6dd3>>::destroy_0794(
                *__vector_layout_d141::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d141::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_cd60(
        this: *mut Self,
        __first: *const list_6dd3,
        __last: *const list_6dd3,
        __n: usize,
    ) {
        let mut tx = vector_e717__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ebc5(
            __vector_layout_d141::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_28e04(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<list_6dd3>);
            __Cr___split_buffer_03b59::<list_6dd3>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_d141::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_d141::__relocate___split_buffer_e460_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_fe57(this: *mut Self, __args: *mut list_6dd3) -> *mut list_6dd3 {
        rt::local!(v, __Cr___split_buffer_03b59<list_6dd3>);
        __Cr___split_buffer_03b59::<list_6dd3>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d141::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1d76::end(v as *mut __split_buffer_size_layout_1d76);
        allocator_traits::<allocator<list_6dd3>>::__Cr_construct_T_T_T_361_71571(
            *__vector_layout_d141::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1d76::__set_sentinel(v as *mut __split_buffer_size_layout_1d76, end);
        __vector_layout_d141::__relocate___split_buffer_e460_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_1eb5(this: *mut Self, __args: *mut list_6dd3) -> *mut list_6dd3 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list_6dd3>>::__Cr_construct_T_T_T_361_71571(
                *__vector_layout_d141::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d141::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d141::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_fe57(this, __args);
        }
        __vector_layout_d141::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_ae935(this: *mut Self) {
        vector_list_tuple_string_CopyableAny___destroy_vector::__Cr_call_237e1(
            &mut vector_list_tuple_string_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_list_tuple_string_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_0fc1::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<list_tuple_string_CopyableAny>,
        >::select_on_container_copy_construction(
            *__vector_layout_0fc1::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_2847(
            this,
            __vector_layout_0fc1::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_0fc1::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        __x: *mut list_tuple_string_CopyableAny,
    ) {
        Self::emplace_back_list_tuple_string_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f4245(this: *mut Self) {
        Self::__base_destruct_at_end_list_tuple_string_CopyableAny_ptr(
            this,
            __vector_layout_0fc1::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2847(
        this: *mut Self,
        __first: *const list_tuple_string_CopyableAny,
        __last: *const list_tuple_string_CopyableAny,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_noexceptions<vector_list_tuple_string_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_list_tuple_string_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_list_tuple_string_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9aa9(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_list_tuple_string_CopyableAny___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut list_tuple_string_CopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout_0fc1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::destroy_list_tuple_string_CopyableAny_0(
                *__vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0fc1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9aa9(
        this: *mut Self,
        __first: *const list_tuple_string_CopyableAny,
        __last: *const list_tuple_string_CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_list_tuple_string_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6537(
            __vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_3d835(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<list_tuple_string_CopyableAny>);
            __Cr___split_buffer_03b59::<list_tuple_string_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_0fc1::__relocate___split_buffer_7c13_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_list_tuple_string_CopyableAny(
        this: *mut Self,
        __args: *mut list_tuple_string_CopyableAny,
    ) -> *mut list_tuple_string_CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<list_tuple_string_CopyableAny>);
        __Cr___split_buffer_03b59::<list_tuple_string_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5240::end(v as *mut __split_buffer_size_layout_5240);
        allocator_traits::<allocator<list_tuple_string_CopyableAny>>::__Cr_construct_T_T_T_361_71571(
            *__vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5240::__set_sentinel(v as *mut __split_buffer_size_layout_5240, end);
        __vector_layout_0fc1::__relocate___split_buffer_7c13_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_list_tuple_string_CopyableAny(
        this: *mut Self,
        __args: *mut list_tuple_string_CopyableAny,
    ) -> *mut list_tuple_string_CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::__Cr_construct_T_T_T_361_71571(
                *__vector_layout_0fc1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0fc1::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0fc1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_list_tuple_string_CopyableAny(this, __args);
        }
        __vector_layout_0fc1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_957a {
    #[inline]
    pub unsafe fn __Cr_dtor_f6993(this: *mut Self) {
        vector_957a___destroy_vector::__Cr_call_9ff10(&mut vector_957a___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_957a_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_05a5::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<list_c7b7>>::select_on_container_copy_construction(
                *__vector_layout_05a5::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_c49f(
            this,
            __vector_layout_05a5::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_05a5::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_list_c7b7_ref(this: *mut Self, __x: *mut list_c7b7) { Self::emplace_back_45c2(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_1d202(this: *mut Self) {
        Self::__base_destruct_at_end_list_c7b7_ptr(this, __vector_layout_05a5::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __init_with_size_c49f(
        this: *mut Self,
        __first: *const list_c7b7,
        __last: *const list_c7b7,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_957a___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_957a___destroy_vector>(
            &raw mut guard,
            vector_957a___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_fad4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_957a___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list_c7b7_ptr(this: *mut Self, __new_last: *mut list_c7b7) {
        let mut soon_to_be_end = __vector_layout_05a5::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<list_c7b7>>::destroy_cb63(
                *__vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_05a5::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_fad4(
        this: *mut Self,
        __first: *const list_c7b7,
        __last: *const list_c7b7,
        __n: usize,
    ) {
        let mut tx = vector_957a__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_f081(
            __vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_16a26(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<list_c7b7>);
            __Cr___split_buffer_03b59::<list_c7b7>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_05a5::__relocate___split_buffer_b2c9_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_b644(this: *mut Self, __args: *mut list_c7b7) -> *mut list_c7b7 {
        rt::local!(v, __Cr___split_buffer_03b59<list_c7b7>);
        __Cr___split_buffer_03b59::<list_c7b7>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1e35::end(v as *mut __split_buffer_size_layout_1e35);
        allocator_traits::<allocator<list_c7b7>>::__Cr_construct_T_T_T_361_71571(
            *__vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1e35::__set_sentinel(v as *mut __split_buffer_size_layout_1e35, end);
        __vector_layout_05a5::__relocate___split_buffer_b2c9_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_45c2(this: *mut Self, __args: *mut list_c7b7) -> *mut list_c7b7 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list_c7b7>>::__Cr_construct_T_T_T_361_71571(
                *__vector_layout_05a5::__alloc(&raw mut (*this).__layout_),
                __vector_layout_05a5::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_05a5::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_b644(this, __args);
        }
        __vector_layout_05a5::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_358e {
    #[inline]
    pub unsafe fn __Cr_dtor_f5582(this: *mut Self) {
        vector_358e___destroy_vector::__Cr_call_487ae(&mut vector_358e___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_358e_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_d879::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<list_24c3>>::select_on_container_copy_construction(
                *__vector_layout_d879::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_7e61(
            this,
            __vector_layout_d879::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_d879::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_list_24c3_ref(this: *mut Self, __x: *mut list_24c3) { Self::emplace_back_6a32(this, __x); }

    #[inline]
    pub unsafe fn __Cr_clear_baf05(this: *mut Self) {
        Self::__base_destruct_at_end_list_24c3_ptr(this, __vector_layout_d879::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __init_with_size_7e61(
        this: *mut Self,
        __first: *const list_24c3,
        __last: *const list_24c3,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_358e___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_358e___destroy_vector>(
            &raw mut guard,
            vector_358e___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_7f3c(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_358e___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list_24c3_ptr(this: *mut Self, __new_last: *mut list_24c3) {
        let mut soon_to_be_end = __vector_layout_d879::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<list_24c3>>::destroy_e316(
                *__vector_layout_d879::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d879::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_7f3c(
        this: *mut Self,
        __first: *const list_24c3,
        __last: *const list_24c3,
        __n: usize,
    ) {
        let mut tx = vector_358e__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8d8e(
            __vector_layout_d879::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_a388d(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<list_24c3>);
            __Cr___split_buffer_03b59::<list_24c3>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_d879::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_d879::__relocate___split_buffer_a46f_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_33a6(this: *mut Self, __args: *mut list_24c3) -> *mut list_24c3 {
        rt::local!(v, __Cr___split_buffer_03b59<list_24c3>);
        __Cr___split_buffer_03b59::<list_24c3>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d879::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3c82::end(v as *mut __split_buffer_size_layout_3c82);
        allocator_traits::<allocator<list_24c3>>::construct_2a61(
            *__vector_layout_d879::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3c82::__set_sentinel(v as *mut __split_buffer_size_layout_3c82, end);
        __vector_layout_d879::__relocate___split_buffer_a46f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_6a32(this: *mut Self, __args: *mut list_24c3) -> *mut list_24c3 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list_24c3>>::construct_2a61(
                *__vector_layout_d879::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d879::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d879::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_33a6(this, __args);
        }
        __vector_layout_d879::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_map_string_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_a5bfa(this: *mut Self) {
        vector_map_string_Value___destroy_vector::__Cr_call_17094(&mut vector_map_string_Value___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3e6ad(this: *mut Self) {
        Self::__base_destruct_at_end_map_string_Value_ptr(
            this,
            __vector_layout_map_string_Value_36c4::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_map_string_Value_ptr(this: *mut Self, __new_last: *mut map_string_Value) {
        let mut soon_to_be_end = __vector_layout_map_string_Value_36c4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<map_string_Value>>::destroy_map_string_Value_0(
                *__vector_layout_map_string_Value_36c4::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_map_string_Value_36c4::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_optional_ASTNode {
    #[inline]
    pub unsafe fn __Cr_dtor_3ec58(this: *mut Self) {
        vector_optional_ASTNode___destroy_vector::__Cr_call_002dc(&mut vector_optional_ASTNode___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_optional_ASTNode_ref(
        this: *mut Self,
        __x: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        Self::emplace_back_optional_ASTNode(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_340a8(this: *mut Self) {
        Self::__base_destruct_at_end_optional_ASTNode_ptr(
            this,
            __vector_layout_optional_ASTNode_bbc6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_optional_ASTNode_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        let mut soon_to_be_end = __vector_layout_optional_ASTNode_bbc6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_optional_ASTNode>::destroy_optional_ASTNode_0(
                *__vector_layout_optional_ASTNode_bbc6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_optional_ASTNode_bbc6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_optional_ASTNode(
        this: *mut Self,
        __args: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) -> *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
        rt::local!(v, __split_buffer_optional_ASTNode_dbb1);
        __split_buffer_optional_ASTNode_dbb1::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_optional_ASTNode_bbc6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_aec3::end(v as *mut __split_buffer_size_layout_aec3);
        allocator_traits::<allocator_optional_ASTNode>::construct_optional_ASTNode_148b(
            *__vector_layout_optional_ASTNode_bbc6::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_aec3::__set_sentinel(v as *mut __split_buffer_size_layout_aec3, end);
        __vector_layout_optional_ASTNode_bbc6::__relocate___split_buffer_optional_ASTNode_dbb1_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_optional_ASTNode(
        this: *mut Self,
        __args: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) -> *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_optional_ASTNode>::construct_optional_ASTNode_148b(
                *__vector_layout_optional_ASTNode_bbc6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_optional_ASTNode_bbc6::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_optional_ASTNode_bbc6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_optional_ASTNode(this, __args);
        }
        __vector_layout_optional_ASTNode_bbc6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_4495 {
    #[inline]
    pub unsafe fn __Cr_dtor_1a42f(this: *mut Self) {
        vector_4495___destroy_vector::__Cr_call_c8680(&mut vector_4495___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_pair_span_const_u8_9d38_ref(this: *mut Self, __x: *mut pair_span_const_u8_9d38) {
        Self::emplace_back_ab9e(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_7dd75(this: *mut Self) {
        Self::__base_destruct_at_end_pair_span_const_u8_9d38_ptr(
            this,
            __vector_layout_678f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_span_const_u8_9d38_ptr(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_9d38,
    ) {
        let mut soon_to_be_end = __vector_layout_678f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_span_const_u8_9d38>>::destroy_d9d3(
                *__vector_layout_678f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_678f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_6913(
        this: *mut Self,
        __args: *mut pair_span_const_u8_9d38,
    ) -> *mut pair_span_const_u8_9d38 {
        rt::local!(v, __Cr___split_buffer_03b59<pair_span_const_u8_9d38>);
        __Cr___split_buffer_03b59::<pair_span_const_u8_9d38>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_678f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0d63::end(v as *mut __split_buffer_size_layout_0d63);
        allocator_traits::<allocator<pair_span_const_u8_9d38>>::__Cr_construct_T_T_T_361_f184f(
            *__vector_layout_678f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0d63::__set_sentinel(v as *mut __split_buffer_size_layout_0d63, end);
        __vector_layout_678f::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_span_const_u8_9d38>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ab9e(
        this: *mut Self,
        __args: *mut pair_span_const_u8_9d38,
    ) -> *mut pair_span_const_u8_9d38 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_span_const_u8_9d38>>::__Cr_construct_T_T_T_361_f184f(
                *__vector_layout_678f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_678f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_678f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_6913(this, __args);
        }
        __vector_layout_678f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_string_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_958d2(this: *mut Self) {
        vector_pair_string_Value___destroy_vector::__Cr_call_0538e(
            &mut vector_pair_string_Value___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_1be32(this: *mut Self) {
        Self::__base_destruct_at_end_pair_string_Value_ptr(
            this,
            __vector_layout_ab17::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_string_Value_ptr(
        this: *mut Self,
        __new_last: *mut pair_const_string_Value,
    ) {
        let mut soon_to_be_end = __vector_layout_ab17::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_const_string_Value>>::__Cr_destroy_T_T_372_fb3e1(
                *__vector_layout_ab17::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ab17::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_875d6(this: *mut Self) {
        vector_pair_vector_i32_vector_i32___destroy_vector::__Cr_call_46779(
            &mut vector_pair_vector_i32_vector_i32___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_pair_vector_i32_vector_i32(
        this: *mut Self,
        __il: initializer_list_pair_vector_i32_vector_i32,
    ) {
        (*this).__layout_ = __vector_layout_f6aa::new();
        Self::__init_with_size_7588(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_d3ab4(this: *mut Self) {
        Self::__base_destruct_at_end_pair_vector_i32_vector_i32_ptr(
            this,
            __vector_layout_f6aa::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_7588(
        this: *mut Self,
        __first: *const pair<vector_i32, vector_i32>,
        __last: *const pair<vector_i32, vector_i32>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_pair_vector_i32_vector_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_pair_vector_i32_vector_i32___destroy_vector>(
            &raw mut guard,
            vector_pair_vector_i32_vector_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_20dd(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_pair_vector_i32_vector_i32___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_vector_i32_vector_i32_ptr(
        this: *mut Self,
        __new_last: *mut pair<vector_i32, vector_i32>,
    ) {
        let mut soon_to_be_end = __vector_layout_f6aa::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_pair_vector_i32_vector_i32>::destroy_pair_vector_i32_vector_i32_0(
                *__vector_layout_f6aa::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f6aa::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_20dd(
        this: *mut Self,
        __first: *const pair<vector_i32, vector_i32>,
        __last: *const pair<vector_i32, vector_i32>,
        __n: usize,
    ) {
        let mut tx = vector_pair_vector_i32_vector_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_c2d9(
            __vector_layout_f6aa::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_542c {
    #[inline]
    pub unsafe fn __Cr_dtor_23593(this: *mut Self) {
        vector_542c___destroy_vector::__Cr_call_e91cc(&mut vector_542c___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_7ed4(this: *mut Self, __il: initializer_list<pair_3bd7>) {
        (*this).__layout_ = __vector_layout_89a4::new();
        Self::__init_with_size_ec65(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_40b72(this: *mut Self) {
        Self::__base_destruct_at_end_pair_3bd7_ptr(this, __vector_layout_89a4::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __init_with_size_ec65(
        this: *mut Self,
        __first: *const pair_3bd7,
        __last: *const pair_3bd7,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_542c___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_542c___destroy_vector>(
            &raw mut guard,
            vector_542c___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9a95(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_542c___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_3bd7_ptr(this: *mut Self, __new_last: *mut pair_3bd7) {
        let mut soon_to_be_end = __vector_layout_89a4::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_3bd7>>::destroy_d543(
                *__vector_layout_89a4::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_89a4::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9a95(
        this: *mut Self,
        __first: *const pair_3bd7,
        __last: *const pair_3bd7,
        __n: usize,
    ) {
        let mut tx = vector_542c__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_c5ff(
            __vector_layout_89a4::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_pair_u32_string {
    #[inline]
    pub unsafe fn __Cr_dtor_94d18(this: *mut Self) {
        vector_pair_u32_string___destroy_vector::__Cr_call_854c0(&mut vector_pair_u32_string___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_5cfdb(this: *mut Self) {
        Self::__base_destruct_at_end_pair_u32_string_ptr(
            this,
            __vector_layout_pair_u32_string_dd1e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_u32_string_ptr(this: *mut Self, __new_last: *mut pair_const_u32_string) {
        let mut soon_to_be_end = __vector_layout_pair_u32_string_dd1e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_const_u32_string>>::__Cr_destroy_T_T_372_477a5::<u32>(
                *__vector_layout_pair_u32_string_dd1e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_pair_u32_string_dd1e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_string_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_u32_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_u32_string>);
        __Cr___split_buffer_03b59::<pair_const_u32_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_u32_string_dd1e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_89d5::end(v as *mut __split_buffer_size_layout_89d5);
        allocator_traits::<allocator<pair_const_u32_string>>::construct_pair_u32_string_d14f(
            *__vector_layout_pair_u32_string_dd1e::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_89d5::__set_sentinel(v as *mut __split_buffer_size_layout_89d5, end);
        __vector_layout_pair_u32_string_dd1e::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_u32_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_string_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut basic_string<i8>,
    ) -> *mut pair_const_u32_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_u32_string>>::construct_pair_u32_string_d14f(
                *__vector_layout_pair_u32_string_dd1e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_u32_string_dd1e::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_pair_u32_string_dd1e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_string_ref(this, __args, __args_2);
        }
        __vector_layout_pair_u32_string_dd1e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_set_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_84a83(this: *mut Self) {
        vector_set_i32___destroy_vector::__Cr_call_b87ee(&mut vector_set_i32___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_58c8c(this: *mut Self) {
        Self::__base_destruct_at_end_set_i32_ptr(
            this,
            __vector_layout_set_i32_allocator_set_i32::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_set_i32_ptr(this: *mut Self, __new_last: *mut set_i32) {
        let mut soon_to_be_end = __vector_layout_set_i32_allocator_set_i32::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<set_i32>>::destroy_set_i32_0(
                *__vector_layout_set_i32_allocator_set_i32::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_set_i32_allocator_set_i32::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_164e {
    #[inline]
    pub unsafe fn __Cr_dtor_dc3fc(this: *mut Self) {
        vector_164e___destroy_vector::__Cr_call_2181a(&mut vector_164e___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_164e_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_b27f::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::select_on_container_copy_construction(
                *__vector_layout_b27f::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_cbcf(
            this,
            __vector_layout_b27f::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_b27f::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_CopyableAny_7dda_ref(this: *mut Self, __x: *mut tuple_CopyableAny_7dda) {
        Self::emplace_back_7081(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c9d69(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_CopyableAny_7dda_ptr(
            this,
            __vector_layout_b27f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_cbcf(
        this: *mut Self,
        __first: *const tuple_CopyableAny_7dda,
        __last: *const tuple_CopyableAny_7dda,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_164e___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_164e___destroy_vector>(
            &raw mut guard,
            vector_164e___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_2430(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_164e___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_CopyableAny_7dda_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_7dda,
    ) {
        let mut soon_to_be_end = __vector_layout_b27f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::destroy_6899(
                *__vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b27f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_2430(
        this: *mut Self,
        __first: *const tuple_CopyableAny_7dda,
        __last: *const tuple_CopyableAny_7dda,
        __n: usize,
    ) {
        let mut tx = vector_164e__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_2d7d(
            __vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_092f3(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_7dda>);
            __Cr___split_buffer_03b59::<tuple_CopyableAny_7dda>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_b27f::__relocate___split_buffer_f09f_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_7ef9(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_7dda,
    ) -> *mut tuple_CopyableAny_7dda {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_7dda>);
        __Cr___split_buffer_03b59::<tuple_CopyableAny_7dda>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5781::end(v as *mut __split_buffer_size_layout_5781);
        allocator_traits::<allocator<tuple_CopyableAny_7dda>>::construct_6e28(
            *__vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5781::__set_sentinel(v as *mut __split_buffer_size_layout_5781, end);
        __vector_layout_b27f::__relocate___split_buffer_f09f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_7081(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_7dda,
    ) -> *mut tuple_CopyableAny_7dda {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::construct_6e28(
                *__vector_layout_b27f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b27f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b27f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_7ef9(this, __args);
        }
        __vector_layout_b27f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_9bb9 {
    #[inline]
    pub unsafe fn __Cr_dtor_0343a(this: *mut Self) {
        vector_9bb9___destroy_vector::__Cr_call_c8f84(&mut vector_9bb9___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_9bb9_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_ba69::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::select_on_container_copy_construction(
                *__vector_layout_ba69::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_faf9(
            this,
            __vector_layout_ba69::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_ba69::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_CopyableAny_aefe_ref(this: *mut Self, __x: *mut tuple_CopyableAny_aefe) {
        Self::emplace_back_d6ec(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_7f7e6(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_CopyableAny_aefe_ptr(
            this,
            __vector_layout_ba69::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_faf9(
        this: *mut Self,
        __first: *const tuple_CopyableAny_aefe,
        __last: *const tuple_CopyableAny_aefe,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_9bb9___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_9bb9___destroy_vector>(
            &raw mut guard,
            vector_9bb9___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9ea4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_9bb9___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_CopyableAny_aefe_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_aefe,
    ) {
        let mut soon_to_be_end = __vector_layout_ba69::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::destroy_eb58(
                *__vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ba69::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9ea4(
        this: *mut Self,
        __first: *const tuple_CopyableAny_aefe,
        __last: *const tuple_CopyableAny_aefe,
        __n: usize,
    ) {
        let mut tx = vector_9bb9__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ea13(
            __vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_5bc0f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_aefe>);
            __Cr___split_buffer_03b59::<tuple_CopyableAny_aefe>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_ba69::__relocate___split_buffer_e3b2_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_e994(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_aefe,
    ) -> *mut tuple_CopyableAny_aefe {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_aefe>);
        __Cr___split_buffer_03b59::<tuple_CopyableAny_aefe>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_4213_34213::end(v as *mut __Cr___split_buffer_size_layout_4213_34213);
        allocator_traits::<allocator<tuple_CopyableAny_aefe>>::construct_7fc9(
            *__vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_4213_34213::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_4213_34213,
            end,
        );
        __vector_layout_ba69::__relocate___split_buffer_e3b2_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_d6ec(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_aefe,
    ) -> *mut tuple_CopyableAny_aefe {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::construct_7fc9(
                *__vector_layout_ba69::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ba69::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ba69::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_e994(this, __args);
        }
        __vector_layout_ba69::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_52f98(this: *mut Self) {
        vector_tuple_CopyableAny_CopyableAny___destroy_vector::__Cr_call_5aab0(
            &mut vector_tuple_CopyableAny_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_CopyableAny_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_49ae::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_CopyableAny_CopyableAny>,
        >::select_on_container_copy_construction(
            *__vector_layout_49ae::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_f5f1(
            this,
            __vector_layout_49ae::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_49ae::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_CopyableAny_CopyableAny_ref(
        this: *mut Self,
        __x: *mut tuple_CopyableAny_CopyableAny,
    ) {
        Self::emplace_back_tuple_CopyableAny_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_08a63(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_CopyableAny_CopyableAny_ptr(
            this,
            __vector_layout_49ae::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_f5f1(
        this: *mut Self,
        __first: *const tuple_CopyableAny_CopyableAny,
        __last: *const tuple_CopyableAny_CopyableAny,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_noexceptions<vector_tuple_CopyableAny_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_CopyableAny_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_tuple_CopyableAny_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_14ed(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_CopyableAny_CopyableAny___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_CopyableAny_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_CopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout_49ae::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::destroy_tuple_CopyableAny_CopyableAny_0(
                *__vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_49ae::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_14ed(
        this: *mut Self,
        __first: *const tuple_CopyableAny_CopyableAny,
        __last: *const tuple_CopyableAny_CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_tuple_CopyableAny_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7539(
            __vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_57992(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny>);
            __Cr___split_buffer_03b59::<tuple_CopyableAny_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_49ae::__relocate___split_buffer_2e03_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) -> *mut tuple_CopyableAny_CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny>);
        __Cr___split_buffer_03b59::<tuple_CopyableAny_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_35f7::end(v as *mut __split_buffer_size_layout_35f7);
        allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::construct_584c(
            *__vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_35f7::__set_sentinel(v as *mut __split_buffer_size_layout_35f7, end);
        __vector_layout_49ae::__relocate___split_buffer_2e03_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) -> *mut tuple_CopyableAny_CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::construct_584c(
                *__vector_layout_49ae::__alloc(&raw mut (*this).__layout_),
                __vector_layout_49ae::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_49ae::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_CopyableAny_CopyableAny(this, __args);
        }
        __vector_layout_49ae::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_493e8(this: *mut Self) {
        vector_tuple_CopyableAny___destroy_vector::__Cr_call_291a9(
            &mut vector_tuple_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_3d99::__Cr_new_T_3ed6f(
            allocator_traits_allocator_tuple_CopyableAny::select_on_container_copy_construction(
                *__vector_layout_3d99::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_d8e8(
            this,
            __vector_layout_3d99::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_3d99::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_CopyableAny_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<CopyableAny>) {
        Self::emplace_back_tuple_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ab70e(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_CopyableAny_ptr(
            this,
            __vector_layout_3d99::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_d8e8(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<CopyableAny>,
        __last: *const __Cr_tuple_39ed7<CopyableAny>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_tuple_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_e20e(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) {
        let mut soon_to_be_end = __vector_layout_3d99::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_tuple_CopyableAny::destroy_tuple_CopyableAny_0(
                *__vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3d99::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_e20e(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<CopyableAny>,
        __last: *const __Cr_tuple_39ed7<CopyableAny>,
        __n: usize,
    ) {
        let mut tx = vector_tuple_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0c96(
            __vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_92fa6(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_3d99::__relocate___split_buffer_6ea2_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<CopyableAny> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f8b9::end(v as *mut __split_buffer_size_layout_f8b9);
        allocator_traits_allocator_tuple_CopyableAny::construct_7c63(
            *__vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f8b9::__set_sentinel(v as *mut __split_buffer_size_layout_f8b9, end);
        __vector_layout_3d99::__relocate___split_buffer_6ea2_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_tuple_CopyableAny::construct_7c63(
                *__vector_layout_3d99::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3d99::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3d99::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_CopyableAny(this, __args);
        }
        __vector_layout_3d99::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_70a6 {
    #[inline]
    pub unsafe fn __Cr_dtor_08826(this: *mut Self) {
        vector_70a6___destroy_vector::__Cr_call_fefe7(&mut vector_70a6___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_70a6_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_f54d::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_b38f>>::select_on_container_copy_construction(
                *__vector_layout_f54d::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_86a1(
            this,
            __vector_layout_f54d::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f54d::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_b38f_ref(this: *mut Self, __x: *mut tuple_b38f) {
        Self::emplace_back_8b8c(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c6837(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_b38f_ptr(
            this,
            __vector_layout_f54d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_86a1(
        this: *mut Self,
        __first: *const tuple_b38f,
        __last: *const tuple_b38f,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_70a6___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_70a6___destroy_vector>(
            &raw mut guard,
            vector_70a6___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_e878(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_70a6___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_b38f_ptr(this: *mut Self, __new_last: *mut tuple_b38f) {
        let mut soon_to_be_end = __vector_layout_f54d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_b38f>>::destroy_d465(
                *__vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f54d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_e878(
        this: *mut Self,
        __first: *const tuple_b38f,
        __last: *const tuple_b38f,
        __n: usize,
    ) {
        let mut tx = vector_70a6__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0d76(
            __vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_ae165(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_b38f>);
            __Cr___split_buffer_03b59::<tuple_b38f>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_f54d::__relocate___split_buffer_604b_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ce84(this: *mut Self, __args: *mut tuple_b38f) -> *mut tuple_b38f {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_b38f>);
        __Cr___split_buffer_03b59::<tuple_b38f>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_09b0::end(v as *mut __split_buffer_size_layout_09b0);
        allocator_traits::<allocator<tuple_b38f>>::construct_5d11(
            *__vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_09b0::__set_sentinel(v as *mut __split_buffer_size_layout_09b0, end);
        __vector_layout_f54d::__relocate___split_buffer_604b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_8b8c(this: *mut Self, __args: *mut tuple_b38f) -> *mut tuple_b38f {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_b38f>>::construct_5d11(
                *__vector_layout_f54d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f54d::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f54d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ce84(this, __args);
        }
        __vector_layout_f54d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_8c51 {
    #[inline]
    pub unsafe fn __Cr_dtor_83c19(this: *mut Self) {
        vector_8c51___destroy_vector::__Cr_call_6c26b(&mut vector_8c51___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_8c51_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_5672::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_1705>>::select_on_container_copy_construction(
                *__vector_layout_5672::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_4dd0(
            this,
            __vector_layout_5672::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_5672::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_1705_ref(this: *mut Self, __x: *mut tuple_1705) {
        Self::emplace_back_6cac(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e466f(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_1705_ptr(
            this,
            __vector_layout_5672::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_4dd0(
        this: *mut Self,
        __first: *const tuple_1705,
        __last: *const tuple_1705,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_8c51___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_8c51___destroy_vector>(
            &raw mut guard,
            vector_8c51___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_77f9(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_8c51___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_1705_ptr(this: *mut Self, __new_last: *mut tuple_1705) {
        let mut soon_to_be_end = __vector_layout_5672::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_1705>>::destroy_1121(
                *__vector_layout_5672::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5672::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_77f9(
        this: *mut Self,
        __first: *const tuple_1705,
        __last: *const tuple_1705,
        __n: usize,
    ) {
        let mut tx = vector_8c51__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ced1(
            __vector_layout_5672::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_8b495(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_1705>);
            __Cr___split_buffer_03b59::<tuple_1705>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_5672::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_5672::__relocate___split_buffer_c18b_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_8485(this: *mut Self, __args: *mut tuple_1705) -> *mut tuple_1705 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_1705>);
        __Cr___split_buffer_03b59::<tuple_1705>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5672::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_19de::end(v as *mut __split_buffer_size_layout_19de);
        allocator_traits::<allocator<tuple_1705>>::construct_ad11(
            *__vector_layout_5672::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_19de::__set_sentinel(v as *mut __split_buffer_size_layout_19de, end);
        __vector_layout_5672::__relocate___split_buffer_c18b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_6cac(this: *mut Self, __args: *mut tuple_1705) -> *mut tuple_1705 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_1705>>::construct_ad11(
                *__vector_layout_5672::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5672::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5672::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_8485(this, __args);
        }
        __vector_layout_5672::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_a206 {
    #[inline]
    pub unsafe fn __Cr_dtor_259c8(this: *mut Self) {
        vector_a206___destroy_vector::__Cr_call_bb76e(&mut vector_a206___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_a206_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_8cf9::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_c20e>>::select_on_container_copy_construction(
                *__vector_layout_8cf9::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_2090(
            this,
            __vector_layout_8cf9::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_8cf9::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_c20e_ref(this: *mut Self, __x: *mut tuple_c20e) {
        Self::emplace_back_6b3f(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_2da42(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_c20e_ptr(
            this,
            __vector_layout_8cf9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2090(
        this: *mut Self,
        __first: *const tuple_c20e,
        __last: *const tuple_c20e,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_a206___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_a206___destroy_vector>(
            &raw mut guard,
            vector_a206___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_4606(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_a206___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_c20e_ptr(this: *mut Self, __new_last: *mut tuple_c20e) {
        let mut soon_to_be_end = __vector_layout_8cf9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_c20e>>::destroy_cda6(
                *__vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8cf9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_4606(
        this: *mut Self,
        __first: *const tuple_c20e,
        __last: *const tuple_c20e,
        __n: usize,
    ) {
        let mut tx = vector_a206__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_f124(
            __vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_09ea8(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_c20e>);
            __Cr___split_buffer_03b59::<tuple_c20e>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_8cf9::__relocate___split_buffer_2f7d_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_d182(this: *mut Self, __args: *mut tuple_c20e) -> *mut tuple_c20e {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_c20e>);
        __Cr___split_buffer_03b59::<tuple_c20e>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c786::end(v as *mut __split_buffer_size_layout_c786);
        allocator_traits::<allocator<tuple_c20e>>::construct_b9fd(
            *__vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c786::__set_sentinel(v as *mut __split_buffer_size_layout_c786, end);
        __vector_layout_8cf9::__relocate___split_buffer_2f7d_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_6b3f(this: *mut Self, __args: *mut tuple_c20e) -> *mut tuple_c20e {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_c20e>>::construct_b9fd(
                *__vector_layout_8cf9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8cf9::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_8cf9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_d182(this, __args);
        }
        __vector_layout_8cf9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_59b6 {
    #[inline]
    pub unsafe fn __Cr_dtor_67372(this: *mut Self) {
        vector_59b6___destroy_vector::__Cr_call_713a8(&mut vector_59b6___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_59b6_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_6d17::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_5abf>>::select_on_container_copy_construction(
                *__vector_layout_6d17::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_9bf0(
            this,
            __vector_layout_6d17::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_6d17::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_5abf_ref(this: *mut Self, __x: *mut tuple_5abf) {
        Self::emplace_back_9371(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0099f(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_5abf_ptr(
            this,
            __vector_layout_6d17::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9bf0(
        this: *mut Self,
        __first: *const tuple_5abf,
        __last: *const tuple_5abf,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_59b6___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_59b6___destroy_vector>(
            &raw mut guard,
            vector_59b6___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_6394(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_59b6___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_5abf_ptr(this: *mut Self, __new_last: *mut tuple_5abf) {
        let mut soon_to_be_end = __vector_layout_6d17::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_5abf>>::destroy_5a77(
                *__vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6d17::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_6394(
        this: *mut Self,
        __first: *const tuple_5abf,
        __last: *const tuple_5abf,
        __n: usize,
    ) {
        let mut tx = vector_59b6__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_2759(
            __vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_1f4cd(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_5abf>);
            __Cr___split_buffer_03b59::<tuple_5abf>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_6d17::__relocate___split_buffer_8d7d_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_d812(this: *mut Self, __args: *mut tuple_5abf) -> *mut tuple_5abf {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_5abf>);
        __Cr___split_buffer_03b59::<tuple_5abf>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4496::end(v as *mut __split_buffer_size_layout_4496);
        allocator_traits::<allocator<tuple_5abf>>::construct_d008(
            *__vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4496::__set_sentinel(v as *mut __split_buffer_size_layout_4496, end);
        __vector_layout_6d17::__relocate___split_buffer_8d7d_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_9371(this: *mut Self, __args: *mut tuple_5abf) -> *mut tuple_5abf {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_5abf>>::construct_d008(
                *__vector_layout_6d17::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6d17::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6d17::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_d812(this, __args);
        }
        __vector_layout_6d17::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_7325 {
    #[inline]
    pub unsafe fn __Cr_dtor_d726c(this: *mut Self) {
        vector_7325___destroy_vector::__Cr_call_510b2(&mut vector_7325___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_7325_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_080f::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_8723>>::select_on_container_copy_construction(
                *__vector_layout_080f::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_11ea(
            this,
            __vector_layout_080f::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_080f::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_8723_ref(this: *mut Self, __x: *mut tuple_8723) {
        Self::emplace_back_cf75(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0783c(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_8723_ptr(
            this,
            __vector_layout_080f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_11ea(
        this: *mut Self,
        __first: *const tuple_8723,
        __last: *const tuple_8723,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_7325___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_7325___destroy_vector>(
            &raw mut guard,
            vector_7325___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_42c0(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_7325___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_8723_ptr(this: *mut Self, __new_last: *mut tuple_8723) {
        let mut soon_to_be_end = __vector_layout_080f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_8723>>::destroy_fc4e(
                *__vector_layout_080f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_080f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_42c0(
        this: *mut Self,
        __first: *const tuple_8723,
        __last: *const tuple_8723,
        __n: usize,
    ) {
        let mut tx = vector_7325__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_da44(
            __vector_layout_080f::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_563bd(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_8723>);
            __Cr___split_buffer_03b59::<tuple_8723>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_080f::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_080f::__relocate___split_buffer_f1da_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3e0d(this: *mut Self, __args: *mut tuple_8723) -> *mut tuple_8723 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_8723>);
        __Cr___split_buffer_03b59::<tuple_8723>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_080f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e71c::end(v as *mut __split_buffer_size_layout_e71c);
        allocator_traits::<allocator<tuple_8723>>::construct_02db(
            *__vector_layout_080f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e71c::__set_sentinel(v as *mut __split_buffer_size_layout_e71c, end);
        __vector_layout_080f::__relocate___split_buffer_f1da_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_cf75(this: *mut Self, __args: *mut tuple_8723) -> *mut tuple_8723 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_8723>>::construct_02db(
                *__vector_layout_080f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_080f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_080f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_3e0d(this, __args);
        }
        __vector_layout_080f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ef34 {
    #[inline]
    pub unsafe fn __Cr_dtor_fb52e(this: *mut Self) {
        vector_ef34___destroy_vector::__Cr_call_21b05(&mut vector_ef34___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_ef34_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_ad12::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_292b>>::select_on_container_copy_construction(
                *__vector_layout_ad12::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_2c5e(
            this,
            __vector_layout_ad12::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_ad12::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_292b_ref(this: *mut Self, __x: *mut tuple_292b) {
        Self::emplace_back_bd02(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_aedc2(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_292b_ptr(
            this,
            __vector_layout_ad12::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2c5e(
        this: *mut Self,
        __first: *const tuple_292b,
        __last: *const tuple_292b,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_ef34___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_ef34___destroy_vector>(
            &raw mut guard,
            vector_ef34___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_f959(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_ef34___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_292b_ptr(this: *mut Self, __new_last: *mut tuple_292b) {
        let mut soon_to_be_end = __vector_layout_ad12::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_292b>>::destroy_baa0(
                *__vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ad12::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_f959(
        this: *mut Self,
        __first: *const tuple_292b,
        __last: *const tuple_292b,
        __n: usize,
    ) {
        let mut tx = vector_ef34__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_5222(
            __vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_b6a1f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_292b>);
            __Cr___split_buffer_03b59::<tuple_292b>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_ad12::__relocate___split_buffer_1338_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_db09(this: *mut Self, __args: *mut tuple_292b) -> *mut tuple_292b {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_292b>);
        __Cr___split_buffer_03b59::<tuple_292b>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_76c1::end(v as *mut __split_buffer_size_layout_76c1);
        allocator_traits::<allocator<tuple_292b>>::construct_9777(
            *__vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_76c1::__set_sentinel(v as *mut __split_buffer_size_layout_76c1, end);
        __vector_layout_ad12::__relocate___split_buffer_1338_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_bd02(this: *mut Self, __args: *mut tuple_292b) -> *mut tuple_292b {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_292b>>::construct_9777(
                *__vector_layout_ad12::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ad12::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ad12::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_db09(this, __args);
        }
        __vector_layout_ad12::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_7d3a {
    #[inline]
    pub unsafe fn __Cr_dtor_4eb73(this: *mut Self) {
        vector_7d3a___destroy_vector::__Cr_call_3128d(&mut vector_7d3a___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_7d3a_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_0a6e::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
        >::select_on_container_copy_construction(
            *__vector_layout_0a6e::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_3c47(
            this,
            __vector_layout_0a6e::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_0a6e::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_ASTNode_CopyableAny_CopyableAny_ref(
        this: *mut Self,
        __x: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        Self::emplace_back_7c01(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a5d59(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr(
            this,
            __vector_layout_0a6e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_3c47(
        this: *mut Self,
        __first: *const tuple_ASTNode_CopyableAny_CopyableAny,
        __last: *const tuple_ASTNode_CopyableAny_CopyableAny,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_7d3a___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_7d3a___destroy_vector>(
            &raw mut guard,
            vector_7d3a___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_1d34(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_7d3a___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout_0a6e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::destroy_a97c(
                *__vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0a6e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_1d34(
        this: *mut Self,
        __first: *const tuple_ASTNode_CopyableAny_CopyableAny,
        __last: *const tuple_ASTNode_CopyableAny_CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_7d3a__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_160f(
            __vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_1c614(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny>);
            __Cr___split_buffer_03b59::<tuple_ASTNode_CopyableAny_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_0a6e::__relocate___split_buffer_db0f_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_6a3a(
        this: *mut Self,
        __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny>);
        __Cr___split_buffer_03b59::<tuple_ASTNode_CopyableAny_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7243::end(v as *mut __split_buffer_size_layout_7243);
        allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::construct_ddfa(
            *__vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7243::__set_sentinel(v as *mut __split_buffer_size_layout_7243, end);
        __vector_layout_0a6e::__relocate___split_buffer_db0f_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_7c01(
        this: *mut Self,
        __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::construct_ddfa(
                *__vector_layout_0a6e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0a6e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0a6e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_6a3a(this, __args);
        }
        __vector_layout_0a6e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn __Cr_dtor_4e92a(this: *mut Self) {
        vector_tuple_i32_i32_vector_u8_bool___destroy_vector::__Cr_call_09fd3(
            &mut vector_tuple_i32_i32_vector_u8_bool___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_i32_i32_vector_u8_bool_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_0a5a::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_i32_i32_vector_u8_bool>,
        >::select_on_container_copy_construction(
            *__vector_layout_0a5a::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_a55d(
            this,
            __vector_layout_0a5a::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_0a5a::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        __il: initializer_list<tuple_i32_i32_vector_u8_bool>,
    ) {
        (*this).__layout_ = __vector_layout_0a5a::new();
        Self::__init_with_size_a55d(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn push_back_tuple_i32_i32_vector_u8_bool_ref(this: *mut Self, __x: *mut tuple_i32_i32_vector_u8_bool) {
        Self::emplace_back_tuple_i32_i32_vector_u8_bool(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_453f5(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr(
            this,
            __vector_layout_0a5a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_a55d(
        this: *mut Self,
        __first: *const tuple_i32_i32_vector_u8_bool,
        __last: *const tuple_i32_i32_vector_u8_bool,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_i32_i32_vector_u8_bool___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_i32_i32_vector_u8_bool___destroy_vector>(
            &raw mut guard,
            vector_tuple_i32_i32_vector_u8_bool___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_ee5b(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_i32_i32_vector_u8_bool___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        let mut soon_to_be_end = __vector_layout_0a5a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::destroy_tuple_i32_i32_vector_u8_bool_0(
                *__vector_layout_0a5a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0a5a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_ee5b(
        this: *mut Self,
        __first: *const tuple_i32_i32_vector_u8_bool,
        __last: *const tuple_i32_i32_vector_u8_bool,
        __n: usize,
    ) {
        let mut tx = vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_fbb3(
            __vector_layout_0a5a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        __args: *mut tuple_i32_i32_vector_u8_bool,
    ) -> *mut tuple_i32_i32_vector_u8_bool {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool>);
        __Cr___split_buffer_03b59::<tuple_i32_i32_vector_u8_bool>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0a5a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6aae::end(v as *mut __split_buffer_size_layout_6aae);
        allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::construct_d57c(
            *__vector_layout_0a5a::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6aae::__set_sentinel(v as *mut __split_buffer_size_layout_6aae, end);
        __vector_layout_0a5a::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        __args: *mut tuple_i32_i32_vector_u8_bool,
    ) -> *mut tuple_i32_i32_vector_u8_bool {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::construct_d57c(
                *__vector_layout_0a5a::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0a5a::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0a5a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_i32_i32_vector_u8_bool(this, __args);
        }
        __vector_layout_0a5a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_dtor_dbeb9(this: *mut Self) {
        vector_tuple_i32_i32_vector_u8___destroy_vector::__Cr_call_0d4c8(
            &mut vector_tuple_i32_i32_vector_u8___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_i32_i32_vector_u8_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_fdc6::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_i32_i32_vector_u8>,
        >::select_on_container_copy_construction(
            *__vector_layout_fdc6::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_2c81(
            this,
            __vector_layout_fdc6::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_fdc6::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_i32_i32_vector_u8_ref(this: *mut Self, __x: *mut tuple_i32_i32_vector_u8) {
        Self::emplace_back_tuple_i32_i32_vector_u8(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_43439(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_i32_i32_vector_u8_ptr(
            this,
            __vector_layout_fdc6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2c81(
        this: *mut Self,
        __first: *const tuple_i32_i32_vector_u8,
        __last: *const tuple_i32_i32_vector_u8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_i32_i32_vector_u8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_i32_i32_vector_u8___destroy_vector>(
            &raw mut guard,
            vector_tuple_i32_i32_vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_424d(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_i32_i32_vector_u8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_i32_i32_vector_u8_ptr(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8,
    ) {
        let mut soon_to_be_end = __vector_layout_fdc6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::destroy_tuple_i32_i32_vector_u8_0(
                *__vector_layout_fdc6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fdc6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_424d(
        this: *mut Self,
        __first: *const tuple_i32_i32_vector_u8,
        __last: *const tuple_i32_i32_vector_u8,
        __n: usize,
    ) {
        let mut tx = vector_tuple_i32_i32_vector_u8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_53ec(
            __vector_layout_fdc6::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_i32_i32_vector_u8(
        this: *mut Self,
        __args: *mut tuple_i32_i32_vector_u8,
    ) -> *mut tuple_i32_i32_vector_u8 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8>);
        __Cr___split_buffer_03b59::<tuple_i32_i32_vector_u8>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fdc6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5212::end(v as *mut __split_buffer_size_layout_5212);
        allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::construct_1950(
            *__vector_layout_fdc6::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5212::__set_sentinel(v as *mut __split_buffer_size_layout_5212, end);
        __vector_layout_fdc6::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<tuple_i32_i32_vector_u8>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_i32_i32_vector_u8(
        this: *mut Self,
        __args: *mut tuple_i32_i32_vector_u8,
    ) -> *mut tuple_i32_i32_vector_u8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::construct_1950(
                *__vector_layout_fdc6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fdc6::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_fdc6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_i32_i32_vector_u8(this, __args);
        }
        __vector_layout_fdc6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_e454b(this: *mut Self) {
        vector_tuple_list_CopyableAny___destroy_vector::__Cr_call_94e10(
            &mut vector_tuple_list_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_list_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_c39f::__Cr_new_T_3ed6f(
            allocator_traits_allocator_tuple_list_CopyableAny::select_on_container_copy_construction(
                *__vector_layout_c39f::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_2fdd(
            this,
            __vector_layout_c39f::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_c39f::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_list_CopyableAny_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<list_CopyableAny>) {
        Self::emplace_back_tuple_list_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a5eec(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_list_CopyableAny_ptr(
            this,
            __vector_layout_c39f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2fdd(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_CopyableAny>,
        __last: *const __Cr_tuple_39ed7<list_CopyableAny>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_list_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_list_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_tuple_list_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_2ee5(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_list_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_list_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        let mut soon_to_be_end = __vector_layout_c39f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_tuple_list_CopyableAny::destroy_tuple_list_CopyableAny_0(
                *__vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_c39f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_2ee5(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_CopyableAny>,
        __last: *const __Cr_tuple_39ed7<list_CopyableAny>,
        __n: usize,
    ) {
        let mut tx = vector_tuple_list_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_c818(
            __vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_964df(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_c39f::__relocate___split_buffer_67e9_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_list_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_04d8::end(v as *mut __split_buffer_size_layout_04d8);
        allocator_traits_allocator_tuple_list_CopyableAny::__Cr_construct_T_T_T_361_41c51(
            *__vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_04d8::__set_sentinel(v as *mut __split_buffer_size_layout_04d8, end);
        __vector_layout_c39f::__relocate___split_buffer_67e9_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_list_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_tuple_list_CopyableAny::__Cr_construct_T_T_T_361_41c51(
                *__vector_layout_c39f::__alloc(&raw mut (*this).__layout_),
                __vector_layout_c39f::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_c39f::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_list_CopyableAny(this, __args);
        }
        __vector_layout_c39f::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_caf83(this: *mut Self) {
        vector_tuple_list_i32_list_i32___destroy_vector::__Cr_call_b45b0(
            &mut vector_tuple_list_i32_list_i32___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_list_i32_list_i32_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_9e5d::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_list_i32_list_i32>,
        >::select_on_container_copy_construction(
            *__vector_layout_9e5d::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_e36a(
            this,
            __vector_layout_9e5d::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_9e5d::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_list_i32_list_i32_ref(this: *mut Self, __x: *mut tuple_list_i32_list_i32) {
        Self::emplace_back_tuple_list_i32_list_i32(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f49e8(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_list_i32_list_i32_ptr(
            this,
            __vector_layout_9e5d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_e36a(
        this: *mut Self,
        __first: *const tuple_list_i32_list_i32,
        __last: *const tuple_list_i32_list_i32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_list_i32_list_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_list_i32_list_i32___destroy_vector>(
            &raw mut guard,
            vector_tuple_list_i32_list_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_8f17(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_list_i32_list_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_list_i32_list_i32_ptr(
        this: *mut Self,
        __new_last: *mut tuple_list_i32_list_i32,
    ) {
        let mut soon_to_be_end = __vector_layout_9e5d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::destroy_tuple_list_i32_list_i32_0(
                *__vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_9e5d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_8f17(
        this: *mut Self,
        __first: *const tuple_list_i32_list_i32,
        __last: *const tuple_list_i32_list_i32,
        __n: usize,
    ) {
        let mut tx = vector_tuple_list_i32_list_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6d2c(
            __vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_7a85f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_list_i32_list_i32>);
            __Cr___split_buffer_03b59::<tuple_list_i32_list_i32>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_9e5d::__relocate___split_buffer_47ea_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_list_i32_list_i32(
        this: *mut Self,
        __args: *mut tuple_list_i32_list_i32,
    ) -> *mut tuple_list_i32_list_i32 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_list_i32_list_i32>);
        __Cr___split_buffer_03b59::<tuple_list_i32_list_i32>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_659c::end(v as *mut __split_buffer_size_layout_659c);
        allocator_traits::<allocator<tuple_list_i32_list_i32>>::construct_9d9e(
            *__vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_659c::__set_sentinel(v as *mut __split_buffer_size_layout_659c, end);
        __vector_layout_9e5d::__relocate___split_buffer_47ea_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_list_i32_list_i32(
        this: *mut Self,
        __args: *mut tuple_list_i32_list_i32,
    ) -> *mut tuple_list_i32_list_i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::construct_9d9e(
                *__vector_layout_9e5d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9e5d::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_9e5d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_list_i32_list_i32(this, __args);
        }
        __vector_layout_9e5d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_c082 {
    #[inline]
    pub unsafe fn __Cr_dtor_cfeb6(this: *mut Self) {
        vector_c082___destroy_vector::__Cr_call_c1d01(&mut vector_c082___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_c082_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_5f8e::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_fff1>>::select_on_container_copy_construction(
                *__vector_layout_5f8e::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_2ea6(
            this,
            __vector_layout_5f8e::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_5f8e::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_fff1_ref(this: *mut Self, __x: *mut tuple_fff1) {
        Self::emplace_back_1dd4(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_cc62d(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_fff1_ptr(
            this,
            __vector_layout_5f8e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2ea6(
        this: *mut Self,
        __first: *const tuple_fff1,
        __last: *const tuple_fff1,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_c082___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_c082___destroy_vector>(
            &raw mut guard,
            vector_c082___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_a0fe(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_c082___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_fff1_ptr(this: *mut Self, __new_last: *mut tuple_fff1) {
        let mut soon_to_be_end = __vector_layout_5f8e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_fff1>>::destroy_6918(
                *__vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5f8e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_a0fe(
        this: *mut Self,
        __first: *const tuple_fff1,
        __last: *const tuple_fff1,
        __n: usize,
    ) {
        let mut tx = vector_c082__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7670(
            __vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_bd9ba(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_fff1>);
            __Cr___split_buffer_03b59::<tuple_fff1>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_5f8e::__relocate___split_buffer_74a0_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_585c(this: *mut Self, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_fff1>);
        __Cr___split_buffer_03b59::<tuple_fff1>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2beb::end(v as *mut __split_buffer_size_layout_2beb);
        allocator_traits::<allocator<tuple_fff1>>::construct_7269(
            *__vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2beb::__set_sentinel(v as *mut __split_buffer_size_layout_2beb, end);
        __vector_layout_5f8e::__relocate___split_buffer_74a0_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_1dd4(this: *mut Self, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_fff1>>::construct_7269(
                *__vector_layout_5f8e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5f8e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_5f8e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_585c(this, __args);
        }
        __vector_layout_5f8e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_e2f6 {
    #[inline]
    pub unsafe fn __Cr_dtor_631fa(this: *mut Self) {
        vector_e2f6___destroy_vector::__Cr_call_99f74(&mut vector_e2f6___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_e2f6_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_fc1e::__Cr_new_T_3ed6f(allocator_traits_00ca::select_on_container_copy_construction(
                *__vector_layout_fc1e::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_81ee(
            this,
            __vector_layout_fc1e::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_fc1e::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        __x: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        Self::emplace_back_f4c4(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_5ed46(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr(
            this,
            __vector_layout_fc1e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_81ee(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __last: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_e2f6___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_e2f6___destroy_vector>(
            &raw mut guard,
            vector_e2f6___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_53c1(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_e2f6___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        let mut soon_to_be_end = __vector_layout_fc1e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_00ca::destroy_08da(
                *__vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fc1e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_53c1(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __last: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __n: usize,
    ) {
        let mut tx = vector_e2f6__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_b663(
            __vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_59e11(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_fc1e::__relocate___split_buffer_f20c_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3914(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a643::end(v as *mut __split_buffer_size_layout_a643);
        allocator_traits_00ca::__Cr_construct_T_T_T_361_41c51(
            *__vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a643::__set_sentinel(v as *mut __split_buffer_size_layout_a643, end);
        __vector_layout_fc1e::__relocate___split_buffer_f20c_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_f4c4(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_00ca::__Cr_construct_T_T_T_361_41c51(
                *__vector_layout_fc1e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fc1e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_fc1e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_3914(this, __args);
        }
        __vector_layout_fc1e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_fd53 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b071(this: *mut Self) {
        vector_fd53___destroy_vector::__Cr_call_9a45c(&mut vector_fd53___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_fd53_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_dc70::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_4b37>>::select_on_container_copy_construction(
                *__vector_layout_dc70::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_9422(
            this,
            __vector_layout_dc70::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_dc70::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_4b37_ref(this: *mut Self, __x: *mut tuple_4b37) {
        Self::emplace_back_f5ca(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_a1478(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_4b37_ptr(
            this,
            __vector_layout_dc70::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9422(
        this: *mut Self,
        __first: *const tuple_4b37,
        __last: *const tuple_4b37,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_fd53___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_fd53___destroy_vector>(
            &raw mut guard,
            vector_fd53___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_0efc(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_fd53___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_4b37_ptr(this: *mut Self, __new_last: *mut tuple_4b37) {
        let mut soon_to_be_end = __vector_layout_dc70::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_4b37>>::destroy_ae6e(
                *__vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_dc70::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_0efc(
        this: *mut Self,
        __first: *const tuple_4b37,
        __last: *const tuple_4b37,
        __n: usize,
    ) {
        let mut tx = vector_fd53__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6b51(
            __vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_3cff7(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_4b37>);
            __Cr___split_buffer_03b59::<tuple_4b37>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_dc70::__relocate___split_buffer_8fdd_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_0c2c(this: *mut Self, __args: *mut tuple_4b37) -> *mut tuple_4b37 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_4b37>);
        __Cr___split_buffer_03b59::<tuple_4b37>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6fe3::end(v as *mut __split_buffer_size_layout_6fe3);
        allocator_traits::<allocator<tuple_4b37>>::construct_3a1b(
            *__vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6fe3::__set_sentinel(v as *mut __split_buffer_size_layout_6fe3, end);
        __vector_layout_dc70::__relocate___split_buffer_8fdd_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_f5ca(this: *mut Self, __args: *mut tuple_4b37) -> *mut tuple_4b37 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_4b37>>::construct_3a1b(
                *__vector_layout_dc70::__alloc(&raw mut (*this).__layout_),
                __vector_layout_dc70::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_dc70::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_0c2c(this, __args);
        }
        __vector_layout_dc70::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_5554 {
    #[inline]
    pub unsafe fn __Cr_dtor_d2484(this: *mut Self) {
        vector_5554___destroy_vector::__Cr_call_92f3a(&mut vector_5554___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_5554_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_e0a2::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_7018>>::select_on_container_copy_construction(
                *__vector_layout_e0a2::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_89fa(
            this,
            __vector_layout_e0a2::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_e0a2::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_7018_ref(this: *mut Self, __x: *mut tuple_7018) {
        Self::emplace_back_6f53(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_4f80e(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_7018_ptr(
            this,
            __vector_layout_e0a2::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_89fa(
        this: *mut Self,
        __first: *const tuple_7018,
        __last: *const tuple_7018,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_5554___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_5554___destroy_vector>(
            &raw mut guard,
            vector_5554___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_fd82(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_5554___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_7018_ptr(this: *mut Self, __new_last: *mut tuple_7018) {
        let mut soon_to_be_end = __vector_layout_e0a2::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_7018>>::destroy_eb8f(
                *__vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e0a2::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_fd82(
        this: *mut Self,
        __first: *const tuple_7018,
        __last: *const tuple_7018,
        __n: usize,
    ) {
        let mut tx = vector_5554__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_3124(
            __vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_7e548(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_7018>);
            __Cr___split_buffer_03b59::<tuple_7018>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_e0a2::__relocate___split_buffer_4b67_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_470f(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_7018>);
        __Cr___split_buffer_03b59::<tuple_7018>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_04e4::end(v as *mut __split_buffer_size_layout_04e4);
        allocator_traits::<allocator<tuple_7018>>::construct_2385(
            *__vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_04e4::__set_sentinel(v as *mut __split_buffer_size_layout_04e4, end);
        __vector_layout_e0a2::__relocate___split_buffer_4b67_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_6f53(this: *mut Self, __args: *mut tuple_7018) -> *mut tuple_7018 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_7018>>::construct_2385(
                *__vector_layout_e0a2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e0a2::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_e0a2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_470f(this, __args);
        }
        __vector_layout_e0a2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_82ca {
    #[inline]
    pub unsafe fn __Cr_dtor_f7886(this: *mut Self) {
        vector_82ca___destroy_vector::__Cr_call_be837(&mut vector_82ca___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_82ca_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_f623::__Cr_new_T_3ed6f(allocator_traits_b670::select_on_container_copy_construction(
                *__vector_layout_f623::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_42ae(
            this,
            __vector_layout_f623::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f623::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_a178_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<list_c801>) {
        Self::emplace_back_32ce(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f5ec3(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_a178_ptr(
            this,
            __vector_layout_f623::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_42ae(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_c801>,
        __last: *const __Cr_tuple_39ed7<list_c801>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_82ca___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_82ca___destroy_vector>(
            &raw mut guard,
            vector_82ca___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_8604(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_82ca___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_a178_ptr(this: *mut Self, __new_last: *mut __Cr_tuple_39ed7<list_c801>) {
        let mut soon_to_be_end = __vector_layout_f623::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_b670::destroy_608e(
                *__vector_layout_f623::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f623::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_8604(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_c801>,
        __last: *const __Cr_tuple_39ed7<list_c801>,
        __n: usize,
    ) {
        let mut tx = vector_82ca__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_a114(
            __vector_layout_f623::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_54316(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_c801>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_f623::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_f623::__relocate___split_buffer_a143_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_22de(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_c801>,
    ) -> *mut __Cr_tuple_39ed7<list_c801> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_c801>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f623::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cf28::end(v as *mut __split_buffer_size_layout_cf28);
        allocator_traits_b670::__Cr_construct_T_T_T_361_41c51(
            *__vector_layout_f623::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_cf28::__set_sentinel(v as *mut __split_buffer_size_layout_cf28, end);
        __vector_layout_f623::__relocate___split_buffer_a143_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_32ce(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_c801>,
    ) -> *mut __Cr_tuple_39ed7<list_c801> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_b670::__Cr_construct_T_T_T_361_41c51(
                *__vector_layout_f623::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f623::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f623::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_22de(this, __args);
        }
        __vector_layout_f623::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_9887 {
    #[inline]
    pub unsafe fn __Cr_dtor_8ee1e(this: *mut Self) {
        vector_9887___destroy_vector::__Cr_call_07c27(&mut vector_9887___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_9887_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_7064::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_5bd2>>::select_on_container_copy_construction(
                *__vector_layout_7064::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_0586(
            this,
            __vector_layout_7064::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_7064::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_5bd2_ref(this: *mut Self, __x: *mut tuple_5bd2) {
        Self::emplace_back_23a5(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_80710(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_5bd2_ptr(
            this,
            __vector_layout_7064::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_0586(
        this: *mut Self,
        __first: *const tuple_5bd2,
        __last: *const tuple_5bd2,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_9887___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_9887___destroy_vector>(
            &raw mut guard,
            vector_9887___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_96c0(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_9887___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_5bd2_ptr(this: *mut Self, __new_last: *mut tuple_5bd2) {
        let mut soon_to_be_end = __vector_layout_7064::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_5bd2>>::destroy_tuple_5bd2_ptr(
                *__vector_layout_7064::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_7064::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_96c0(
        this: *mut Self,
        __first: *const tuple_5bd2,
        __last: *const tuple_5bd2,
        __n: usize,
    ) {
        let mut tx = vector_9887__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_9420(
            __vector_layout_7064::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_a1b7f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_5bd2>);
            __Cr___split_buffer_03b59::<tuple_5bd2>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_7064::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_7064::__relocate___split_buffer_5481_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_7c43(this: *mut Self, __args: *mut tuple_5bd2) -> *mut tuple_5bd2 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_5bd2>);
        __Cr___split_buffer_03b59::<tuple_5bd2>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_7064::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2271::end(v as *mut __split_buffer_size_layout_2271);
        allocator_traits::<allocator<tuple_5bd2>>::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_4dbf1(
            *__vector_layout_7064::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2271::__set_sentinel(v as *mut __split_buffer_size_layout_2271, end);
        __vector_layout_7064::__relocate___split_buffer_5481_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_23a5(this: *mut Self, __args: *mut tuple_5bd2) -> *mut tuple_5bd2 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_5bd2>>::__Cr_construct_T_tuple_5bd2_ptr_tuple_5bd2_ref_361_4dbf1(
                *__vector_layout_7064::__alloc(&raw mut (*this).__layout_),
                __vector_layout_7064::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_7064::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_7c43(this, __args);
        }
        __vector_layout_7064::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_891e {
    #[inline]
    pub unsafe fn __Cr_dtor_a9050(this: *mut Self) {
        vector_891e___destroy_vector::__Cr_call_09a6a(&mut vector_891e___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_891e_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_33cf::__Cr_new_T_3ed6f(allocator_traits_ff4b::select_on_container_copy_construction(
                *__vector_layout_33cf::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_3cec(
            this,
            __vector_layout_33cf::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_33cf::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_44cc_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<list_24c3>) {
        Self::emplace_back_7bd6(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ca5e3(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_44cc_ptr(
            this,
            __vector_layout_33cf::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_3cec(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_24c3>,
        __last: *const __Cr_tuple_39ed7<list_24c3>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_891e___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_891e___destroy_vector>(
            &raw mut guard,
            vector_891e___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_dff8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_891e___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_44cc_ptr(this: *mut Self, __new_last: *mut __Cr_tuple_39ed7<list_24c3>) {
        let mut soon_to_be_end = __vector_layout_33cf::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_ff4b::destroy_d1df(
                *__vector_layout_33cf::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_33cf::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_dff8(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<list_24c3>,
        __last: *const __Cr_tuple_39ed7<list_24c3>,
        __n: usize,
    ) {
        let mut tx = vector_891e__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_824a(
            __vector_layout_33cf::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_5311c(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_24c3>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_33cf::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_33cf::__relocate___split_buffer_a400_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_1427(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_24c3>,
    ) -> *mut __Cr_tuple_39ed7<list_24c3> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_24c3>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_33cf::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cc22::end(v as *mut __split_buffer_size_layout_cc22);
        allocator_traits_ff4b::construct_70b4(*__vector_layout_33cf::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_cc22::__set_sentinel(v as *mut __split_buffer_size_layout_cc22, end);
        __vector_layout_33cf::__relocate___split_buffer_a400_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_7bd6(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<list_24c3>,
    ) -> *mut __Cr_tuple_39ed7<list_24c3> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_ff4b::construct_70b4(
                *__vector_layout_33cf::__alloc(&raw mut (*this).__layout_),
                __vector_layout_33cf::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_33cf::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_1427(this, __args);
        }
        __vector_layout_33cf::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_24abf(this: *mut Self) {
        vector_tuple_set_i32_set_i32___destroy_vector::__Cr_call_39dca(
            &mut vector_tuple_set_i32_set_i32___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_b10f9(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_set_i32_set_i32_ptr(
            this,
            __vector_layout_3d43::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_set_i32_set_i32_ptr(
        this: *mut Self,
        __new_last: *mut tuple_set_i32_set_i32,
    ) {
        let mut soon_to_be_end = __vector_layout_3d43::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_set_i32_set_i32>>::destroy_tuple_set_i32_set_i32_0(
                *__vector_layout_3d43::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3d43::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_5e0bd(this: *mut Self) {
        vector_tuple_string_CopyableAny___destroy_vector::__Cr_call_7df0d(
            &mut vector_tuple_string_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_string_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_5826::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<tuple_string_CopyableAny>,
        >::select_on_container_copy_construction(
            *__vector_layout_5826::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_a726(
            this,
            __vector_layout_5826::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_5826::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_string_CopyableAny_ref(this: *mut Self, __x: *mut tuple_string_CopyableAny) {
        Self::emplace_back_tuple_string_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_73b90(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_string_CopyableAny_ptr(
            this,
            __vector_layout_5826::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_a726(
        this: *mut Self,
        __first: *const tuple_string_CopyableAny,
        __last: *const tuple_string_CopyableAny,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_string_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_string_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_tuple_string_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_62fd(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_string_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_string_CopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout_5826::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_string_CopyableAny>>::destroy_tuple_string_CopyableAny_ptr(
                *__vector_layout_5826::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5826::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_62fd(
        this: *mut Self,
        __first: *const tuple_string_CopyableAny,
        __last: *const tuple_string_CopyableAny,
        __n: usize,
    ) {
        let mut tx = vector_tuple_string_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0b99(
            __vector_layout_5826::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_13060(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_string_CopyableAny>);
            __Cr___split_buffer_03b59::<tuple_string_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_5826::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_5826::__relocate___split_buffer_2b2b_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_string_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_string_CopyableAny,
    ) -> *mut tuple_string_CopyableAny {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_string_CopyableAny>);
        __Cr___split_buffer_03b59::<tuple_string_CopyableAny>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5826::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e911::end(v as *mut __split_buffer_size_layout_e911);
        allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_31c23(*__vector_layout_5826::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_e911::__set_sentinel(v as *mut __split_buffer_size_layout_e911, end);
        __vector_layout_5826::__relocate___split_buffer_2b2b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_string_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_string_CopyableAny,
    ) -> *mut tuple_string_CopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_construct_T_tuple_string_CopyableAny_ptr_tuple_string_Cop_31c23(*__vector_layout_5826::__alloc(&raw mut (*this).__layout_), __vector_layout_5826::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_5826::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_string_CopyableAny(this, __args);
        }
        __vector_layout_5826::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_8e0ed(this: *mut Self) {
        vector_tuple_string_string___destroy_vector::__Cr_call_0fc74(
            &mut vector_tuple_string_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_string_string_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_774e::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_string_string>>::select_on_container_copy_construction(
                *__vector_layout_774e::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_7dc0(
            this,
            __vector_layout_774e::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_774e::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_string_string_ref(this: *mut Self, __x: *mut tuple_string_string) {
        Self::emplace_back_tuple_string_string(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ce696(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_string_string_ptr(
            this,
            __vector_layout_774e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_7dc0(
        this: *mut Self,
        __first: *const tuple_string_string,
        __last: *const tuple_string_string,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_string_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_string_string___destroy_vector>(
            &raw mut guard,
            vector_tuple_string_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_6c3d(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_string_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_string_string_ptr(
        this: *mut Self,
        __new_last: *mut tuple_string_string,
    ) {
        let mut soon_to_be_end = __vector_layout_774e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_string_string>>::destroy_tuple_string_string_0(
                *__vector_layout_774e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_774e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_6c3d(
        this: *mut Self,
        __first: *const tuple_string_string,
        __last: *const tuple_string_string,
        __n: usize,
    ) {
        let mut tx = vector_tuple_string_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_012a(
            __vector_layout_774e::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_string_string(
        this: *mut Self,
        __args: *mut tuple_string_string,
    ) -> *mut tuple_string_string {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_string_string>);
        __Cr___split_buffer_03b59::<tuple_string_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_774e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_52c6::end(v as *mut __split_buffer_size_layout_52c6);
        allocator_traits::<allocator<tuple_string_string>>::construct_43d0(
            *__vector_layout_774e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_52c6::__set_sentinel(v as *mut __split_buffer_size_layout_52c6, end);
        __vector_layout_774e::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<tuple_string_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_string_string(
        this: *mut Self,
        __args: *mut tuple_string_string,
    ) -> *mut tuple_string_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_string_string>>::construct_43d0(
                *__vector_layout_774e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_774e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_774e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_string_string(this, __args);
        }
        __vector_layout_774e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_dtor_2dc7f(this: *mut Self) {
        vector_tuple_string_Flags_vector_u8___destroy_vector::__Cr_call_e657d(
            &mut vector_tuple_string_Flags_vector_u8___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_f1056(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_string_Flags_vector_u8_ptr(
            this,
            __vector_layout_9be6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_string_Flags_vector_u8_ptr(
        this: *mut Self,
        __new_last: *mut tuple_string_Flags_vector_u8,
    ) {
        let mut soon_to_be_end = __vector_layout_9be6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_string_Flags_vector_u8>>::destroy_tuple_string_Flags_vector_u8_0(
                *__vector_layout_9be6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_9be6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn __Cr_dtor_7f7a1(this: *mut Self) {
        vector_tuple_string_Flags_vector_u16___destroy_vector::__Cr_call_60df6(
            &mut vector_tuple_string_Flags_vector_u16___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_923b7(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_string_Flags_vector_u16_ptr(
            this,
            __vector_layout_e58b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_string_Flags_vector_u16_ptr(
        this: *mut Self,
        __new_last: *mut tuple_string_Flags_vector_u16,
    ) {
        let mut soon_to_be_end = __vector_layout_e58b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_string_Flags_vector_u16>>::destroy_tuple_string_Flags_vector_u16_0(
                *__vector_layout_e58b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e58b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_tuple_string {
    #[inline]
    pub unsafe fn __Cr_dtor_7f5bb(this: *mut Self) {
        vector_tuple_string___destroy_vector::__Cr_call_f889d(&mut vector_tuple_string___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_string_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_tuple_string_404c::__Cr_new_T_3ed6f(allocator_traits::<
            allocator_tuple_string,
        >::select_on_container_copy_construction(
            *__vector_layout_tuple_string_404c::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_89eb(
            this,
            __vector_layout_tuple_string_404c::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_tuple_string_404c::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_string_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        Self::emplace_back_tuple_string(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c17e0(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_string_ptr(
            this,
            __vector_layout_tuple_string_404c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_89eb(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<basic_string<i8>>,
        __last: *const __Cr_tuple_39ed7<basic_string<i8>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_string___destroy_vector>(
            &raw mut guard,
            vector_tuple_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9447(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_string_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        let mut soon_to_be_end = __vector_layout_tuple_string_404c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_tuple_string>::destroy_tuple_string_0(
                *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_tuple_string_404c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9447(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<basic_string<i8>>,
        __last: *const __Cr_tuple_39ed7<basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx = vector_tuple_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ed09(
            __vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_string_ref_1060_01186(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
        rt::local!(v, __split_buffer_tuple_string_6d62);
        __split_buffer_tuple_string_6d62::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4a94::end(v as *mut __split_buffer_size_layout_4a94);
        allocator_traits::<allocator_tuple_string>::construct_tuple_string_string_0(
            *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4a94::__set_sentinel(v as *mut __split_buffer_size_layout_4a94, end);
        __vector_layout_tuple_string_404c::__Cr___relocate_T_1d32f::<__split_buffer_tuple_string_6d62>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_string(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
        rt::local!(v, __split_buffer_tuple_string_6d62);
        __split_buffer_tuple_string_6d62::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4a94::end(v as *mut __split_buffer_size_layout_4a94);
        allocator_traits::<allocator_tuple_string>::construct_tuple_string_tuple_string_0(
            *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4a94::__set_sentinel(v as *mut __split_buffer_size_layout_4a94, end);
        __vector_layout_tuple_string_404c::__Cr___relocate_T_1d32f::<__split_buffer_tuple_string_6d62>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_1091_eb27e(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_tuple_string>::construct_tuple_string_string_0(
                *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_tuple_string_404c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_tuple_string_404c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_string_ref_1060_01186(this, __args);
        }
        __vector_layout_tuple_string_404c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_string(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) -> *mut __Cr_tuple_39ed7<basic_string<i8>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_tuple_string>::construct_tuple_string_tuple_string_0(
                *__vector_layout_tuple_string_404c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_tuple_string_404c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_tuple_string_404c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_string(this, __args);
        }
        __vector_layout_tuple_string_404c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_0e9d {
    #[inline]
    pub unsafe fn __Cr_dtor_57bb3(this: *mut Self) {
        vector_0e9d___destroy_vector::__Cr_call_a2da0(&mut vector_0e9d___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_0e9d_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_e9a9::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_8356>>::select_on_container_copy_construction(
                *__vector_layout_e9a9::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_c307(
            this,
            __vector_layout_e9a9::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_e9a9::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_8356_ref(this: *mut Self, __x: *mut tuple_8356) {
        Self::emplace_back_5f47(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_126d4(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_8356_ptr(
            this,
            __vector_layout_e9a9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_c307(
        this: *mut Self,
        __first: *const tuple_8356,
        __last: *const tuple_8356,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_0e9d___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_0e9d___destroy_vector>(
            &raw mut guard,
            vector_0e9d___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_0d82(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_0e9d___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_8356_ptr(this: *mut Self, __new_last: *mut tuple_8356) {
        let mut soon_to_be_end = __vector_layout_e9a9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_8356>>::destroy_2fc3(
                *__vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e9a9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_0d82(
        this: *mut Self,
        __first: *const tuple_8356,
        __last: *const tuple_8356,
        __n: usize,
    ) {
        let mut tx = vector_0e9d__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_2036(
            __vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_ae95f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_8356>);
            __Cr___split_buffer_03b59::<tuple_8356>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_e9a9::__relocate___split_buffer_40ca_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_da33(this: *mut Self, __args: *mut tuple_8356) -> *mut tuple_8356 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_8356>);
        __Cr___split_buffer_03b59::<tuple_8356>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_43cb::end(v as *mut __split_buffer_size_layout_43cb);
        allocator_traits::<allocator<tuple_8356>>::construct_2bb8(
            *__vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_43cb::__set_sentinel(v as *mut __split_buffer_size_layout_43cb, end);
        __vector_layout_e9a9::__relocate___split_buffer_40ca_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_5f47(this: *mut Self, __args: *mut tuple_8356) -> *mut tuple_8356 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_8356>>::construct_2bb8(
                *__vector_layout_e9a9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e9a9::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_e9a9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_da33(this, __args);
        }
        __vector_layout_e9a9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_f0e9e(this: *mut Self) {
        vector_tuple_tuple_CopyableAny___destroy_vector::__Cr_call_49b1b(
            &mut vector_tuple_tuple_CopyableAny___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_tuple_CopyableAny_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_4751::__Cr_new_T_3ed6f(
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::select_on_container_copy_construction(
                *__vector_layout_4751::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_2f5a(
            this,
            __vector_layout_4751::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_4751::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_tuple_CopyableAny_ref(
        this: *mut Self,
        __x: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        Self::emplace_back_tuple_tuple_CopyableAny(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_491b6(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_tuple_CopyableAny_ptr(
            this,
            __vector_layout_4751::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_2f5a(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __last: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_tuple_CopyableAny___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_tuple_CopyableAny___destroy_vector>(
            &raw mut guard,
            vector_tuple_tuple_CopyableAny___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_72d4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_tuple_CopyableAny___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_tuple_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        let mut soon_to_be_end = __vector_layout_4751::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::destroy_tuple_tuple_CopyableAny_0(
                *__vector_layout_4751::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4751::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_72d4(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __last: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __n: usize,
    ) {
        let mut tx = vector_tuple_tuple_CopyableAny__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6b53(
            __vector_layout_4751::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_062c7(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_21ff);
            __split_buffer_21ff::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_4751::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_4751::__relocate___split_buffer_21ff_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_tuple_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
        rt::local!(v, __split_buffer_21ff);
        __split_buffer_21ff::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4751::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0d47::end(v as *mut __split_buffer_size_layout_0d47);
        allocator_traits::<allocator_tuple_tuple_CopyableAny>::construct_717e(
            *__vector_layout_4751::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0d47::__set_sentinel(v as *mut __split_buffer_size_layout_0d47, end);
        __vector_layout_4751::__relocate___split_buffer_21ff_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_tuple_CopyableAny(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::construct_717e(
                *__vector_layout_4751::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4751::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_4751::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_tuple_CopyableAny(this, __args);
        }
        __vector_layout_4751::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_0429 {
    #[inline]
    pub unsafe fn __Cr_dtor_e5256(this: *mut Self) {
        vector_0429___destroy_vector::__Cr_call_008a3(&mut vector_0429___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_0429_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ =
            __vector_layout_f1e1::__Cr_new_T_3ed6f(allocator_traits_f702::select_on_container_copy_construction(
                *__vector_layout_f1e1::__alloc_const(&raw const (*__x).__layout_),
            ));
        Self::__init_with_size_6de7(
            this,
            __vector_layout_f1e1::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f1e1::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_59d1_ref(this: *mut Self, __x: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        Self::emplace_back_5539(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ad4c2(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_59d1_ptr(
            this,
            __vector_layout_f1e1::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_6de7(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<tuple_fff1>,
        __last: *const __Cr_tuple_39ed7<tuple_fff1>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_0429___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_0429___destroy_vector>(
            &raw mut guard,
            vector_0429___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_91c5(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_0429___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_59d1_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        let mut soon_to_be_end = __vector_layout_f1e1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_f702::destroy_c83a(
                *__vector_layout_f1e1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f1e1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_91c5(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<tuple_fff1>,
        __last: *const __Cr_tuple_39ed7<tuple_fff1>,
        __n: usize,
    ) {
        let mut tx = vector_0429__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7c42(
            __vector_layout_f1e1::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_eea21(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>>);
            __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<tuple_fff1>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_f1e1::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_f1e1::__relocate___split_buffer_0a8a_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_be7a(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>>);
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<tuple_fff1>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f1e1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5663::end(v as *mut __split_buffer_size_layout_5663);
        allocator_traits_f702::construct_d6af(*__vector_layout_f1e1::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_5663::__set_sentinel(v as *mut __split_buffer_size_layout_5663, end);
        __vector_layout_f1e1::__relocate___split_buffer_0a8a_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_5539(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) -> *mut __Cr_tuple_39ed7<tuple_fff1> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_f702::construct_d6af(
                *__vector_layout_f1e1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f1e1::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f1e1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_be7a(this, __args);
        }
        __vector_layout_f1e1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_b57b {
    #[inline]
    pub unsafe fn __Cr_dtor_a968f(this: *mut Self) {
        vector_b57b___destroy_vector::__Cr_call_88e54(&mut vector_b57b___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_b57b_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_57ab::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_d73d>>::select_on_container_copy_construction(
                *__vector_layout_57ab::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_66b9(
            this,
            __vector_layout_57ab::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_57ab::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_d73d_ref(this: *mut Self, __x: *mut tuple_d73d) {
        Self::emplace_back_9076(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_72325(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_d73d_ptr(
            this,
            __vector_layout_57ab::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_66b9(
        this: *mut Self,
        __first: *const tuple_d73d,
        __last: *const tuple_d73d,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_b57b___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_b57b___destroy_vector>(
            &raw mut guard,
            vector_b57b___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_755c(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_b57b___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_d73d_ptr(this: *mut Self, __new_last: *mut tuple_d73d) {
        let mut soon_to_be_end = __vector_layout_57ab::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_d73d>>::destroy_tuple_d73d_ptr(
                *__vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_57ab::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_755c(
        this: *mut Self,
        __first: *const tuple_d73d,
        __last: *const tuple_d73d,
        __n: usize,
    ) {
        let mut tx = vector_b57b__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8843(
            __vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_e6443(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<tuple_d73d>);
            __Cr___split_buffer_03b59::<tuple_d73d>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_57ab::__relocate___split_buffer_0adb_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_7a71(this: *mut Self, __args: *mut tuple_d73d) -> *mut tuple_d73d {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_d73d>);
        __Cr___split_buffer_03b59::<tuple_d73d>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fa19::end(v as *mut __split_buffer_size_layout_fa19);
        allocator_traits::<allocator<tuple_d73d>>::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_163ab(
            *__vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fa19::__set_sentinel(v as *mut __split_buffer_size_layout_fa19, end);
        __vector_layout_57ab::__relocate___split_buffer_0adb_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_9076(this: *mut Self, __args: *mut tuple_d73d) -> *mut tuple_d73d {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_d73d>>::__Cr_construct_T_tuple_d73d_ptr_tuple_d73d_ref_361_163ab(
                *__vector_layout_57ab::__alloc(&raw mut (*this).__layout_),
                __vector_layout_57ab::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_57ab::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_7a71(this, __args);
        }
        __vector_layout_57ab::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_6eda6(this: *mut Self) {
        vector_tuple_vector_i32_i32___destroy_vector::__Cr_call_fab98(
            &mut vector_tuple_vector_i32_i32___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_tuple_vector_i32_i32_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_6127::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<tuple_vector_i32_i32>>::select_on_container_copy_construction(
                *__vector_layout_6127::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_8a8d(
            this,
            __vector_layout_6127::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_6127::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_tuple_vector_i32_i32_ref(this: *mut Self, __x: *mut tuple_vector_i32_i32) {
        Self::emplace_back_tuple_vector_i32_i32(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e69e6(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_vector_i32_i32_ptr(
            this,
            __vector_layout_6127::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_8a8d(
        this: *mut Self,
        __first: *const tuple_vector_i32_i32,
        __last: *const tuple_vector_i32_i32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_tuple_vector_i32_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_tuple_vector_i32_i32___destroy_vector>(
            &raw mut guard,
            vector_tuple_vector_i32_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_ce01(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_tuple_vector_i32_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_vector_i32_i32_ptr(
        this: *mut Self,
        __new_last: *mut tuple_vector_i32_i32,
    ) {
        let mut soon_to_be_end = __vector_layout_6127::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_vector_i32_i32>>::destroy_tuple_vector_i32_i32_0(
                *__vector_layout_6127::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6127::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_ce01(
        this: *mut Self,
        __first: *const tuple_vector_i32_i32,
        __last: *const tuple_vector_i32_i32,
        __n: usize,
    ) {
        let mut tx = vector_tuple_vector_i32_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6433(
            __vector_layout_6127::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_vector_i32_i32(
        this: *mut Self,
        __args: *mut tuple_vector_i32_i32,
    ) -> *mut tuple_vector_i32_i32 {
        rt::local!(v, __Cr___split_buffer_03b59<tuple_vector_i32_i32>);
        __Cr___split_buffer_03b59::<tuple_vector_i32_i32>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6127::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c5dc::end(v as *mut __split_buffer_size_layout_c5dc);
        allocator_traits::<allocator<tuple_vector_i32_i32>>::construct_2ce7(
            *__vector_layout_6127::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c5dc::__set_sentinel(v as *mut __split_buffer_size_layout_c5dc, end);
        __vector_layout_6127::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<tuple_vector_i32_i32>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_vector_i32_i32(
        this: *mut Self,
        __args: *mut tuple_vector_i32_i32,
    ) -> *mut tuple_vector_i32_i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<tuple_vector_i32_i32>>::construct_2ce7(
                *__vector_layout_6127::__alloc(&raw mut (*this).__layout_),
                __vector_layout_6127::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_6127::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_vector_i32_i32(this, __args);
        }
        __vector_layout_6127::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_tuple_vector_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_6d131(this: *mut Self) {
        vector_tuple_vector_Module___destroy_vector::__Cr_call_78981(
            &mut vector_tuple_vector_Module___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_facf2(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_vector_Module_ptr(
            this,
            __vector_layout_8b74::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_vector_Module_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<vector_Module>,
    ) {
        let mut soon_to_be_end = __vector_layout_8b74::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_tuple_vector_Module::destroy_tuple_vector_Module_0(
                *__vector_layout_8b74::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8b74::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn __Cr_dtor_e0d43(this: *mut Self) {
        vector_tuple_ModuleGraphSpec___destroy_vector::__Cr_call_843d0(
            &mut vector_tuple_ModuleGraphSpec___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_51209(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_ModuleGraphSpec_ptr(
            this,
            __vector_layout_1455::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_ModuleGraphSpec_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
    ) {
        let mut soon_to_be_end = __vector_layout_1455::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_tuple_ModuleGraphSpec::destroy_tuple_ModuleGraphSpec_0(
                *__vector_layout_1455::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1455::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_5a2f {
    #[inline]
    pub unsafe fn __Cr_dtor_b31c2(this: *mut Self) {
        vector_5a2f___destroy_vector::__Cr_call_e47ad(&mut vector_5a2f___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e21b6(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_WasmOpcode_ca5a_ptr(
            this,
            __vector_layout_644d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_WasmOpcode_ca5a_ptr(
        this: *mut Self,
        __new_last: *mut tuple_WasmOpcode_ca5a,
    ) {
        let mut soon_to_be_end = __vector_layout_644d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple_WasmOpcode_ca5a>>::destroy_e3e5(
                *__vector_layout_644d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_644d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_DeserializeThread {
    #[inline]
    pub unsafe fn __Cr_dtor_89a7d(this: *mut Self) {
        vector_unique_ptr_DeserializeThread___destroy_vector::__Cr_call_75f5e(
            &mut vector_unique_ptr_DeserializeThread___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_75b26(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_DeserializeThread_ptr(
            this,
            __vector_layout_fcff::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_DeserializeThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_DeserializeThread,
    ) {
        let mut soon_to_be_end = __vector_layout_fcff::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_DeserializeThread>>::destroy_unique_ptr_DeserializeThread_0(
                *__vector_layout_fcff::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fcff::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn __Cr_dtor_ee8bd(this: *mut Self) {
        vector_unique_ptr_MergeThread___destroy_vector::__Cr_call_3a84f(
            &mut vector_unique_ptr_MergeThread___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_c46c8(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_MergeThread_ptr(
            this,
            __vector_layout_e2c5::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_MergeThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_MergeThread,
    ) {
        let mut soon_to_be_end = __vector_layout_e2c5::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_MergeThread>>::destroy_unique_ptr_MergeThread_0(
                *__vector_layout_e2c5::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e2c5::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn __Cr_dtor_3e913(this: *mut Self) {
        vector_unique_ptr_CachedData___destroy_vector::__Cr_call_cd7d4(
            &mut vector_unique_ptr_CachedData___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_2760c(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_CachedData_ptr(
            this,
            __vector_layout_1b1b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_CachedData_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CachedData,
    ) {
        let mut soon_to_be_end = __vector_layout_1b1b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_CachedData>>::destroy_unique_ptr_CachedData_0(
                *__vector_layout_1b1b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1b1b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ConsumeCodeCacheTask {
    #[inline]
    pub unsafe fn __Cr_dtor_123b2(this: *mut Self) {
        vector_unique_ptr_ConsumeCodeCacheTask___destroy_vector::__Cr_call_c1435(
            &mut vector_unique_ptr_ConsumeCodeCacheTask___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_a32aa(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr(
            this,
            __vector_layout_b51d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConsumeCodeCacheTask,
    ) {
        let mut soon_to_be_end = __vector_layout_b51d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ConsumeCodeCacheTask>>::destroy_0a4e(
                *__vector_layout_b51d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b51d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_e4cb {
    #[inline]
    pub unsafe fn __Cr_dtor_6073e(this: *mut Self) {
        vector_e4cb___destroy_vector::__Cr_call_064ef(&mut vector_e4cb___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_abba9(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr(
            this,
            __vector_layout_a4b5::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConcurrentAllocationThread,
    ) {
        let mut soon_to_be_end = __vector_layout_a4b5::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_ConcurrentAllocationThread>>::destroy_cacc(
                *__vector_layout_a4b5::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a4b5::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_1b15 {
    #[inline]
    pub unsafe fn __Cr_dtor_543db(this: *mut Self) {
        vector_1b15___destroy_vector::__Cr_call_3a382(&mut vector_1b15___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_ae699(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr(
            this,
            __vector_layout_f581::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_IdentityMapOnClientThread,
    ) {
        let mut soon_to_be_end = __vector_layout_f581::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_IdentityMapOnClientThread>>::destroy_f2c2(
                *__vector_layout_f581::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f581::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_InfiniteLooperThread {
    #[inline]
    pub unsafe fn __Cr_dtor_3267e(this: *mut Self) {
        vector_unique_ptr_InfiniteLooperThread___destroy_vector::__Cr_call_f7777(
            &mut vector_unique_ptr_InfiniteLooperThread___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_dc6df(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_InfiniteLooperThread_ptr(
            this,
            __vector_layout_639c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_InfiniteLooperThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InfiniteLooperThread,
    ) {
        let mut soon_to_be_end = __vector_layout_639c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_InfiniteLooperThread>>::destroy_6f99(
                *__vector_layout_639c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_639c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_0051 {
    #[inline]
    pub unsafe fn __Cr_dtor_c37e0(this: *mut Self) {
        vector_0051___destroy_vector::__Cr_call_99b03(&mut vector_0051___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_f0125(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_9903_ptr(
            this,
            __vector_layout_a551::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_9903_ptr(this: *mut Self, __new_last: *mut unique_ptr_9903) {
        let mut soon_to_be_end = __vector_layout_a551::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_9903>>::destroy_760a(
                *__vector_layout_a551::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a551::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_8754 {
    #[inline]
    pub unsafe fn __Cr_dtor_234e1(this: *mut Self) {
        vector_8754___destroy_vector::__Cr_call_02071(&mut vector_8754___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_a68b8(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr(
            this,
            __vector_layout_ef12::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedFixedArrayAllocationThread,
    ) {
        let mut soon_to_be_end = __vector_layout_ef12::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedFixedArrayAllocationThread>>::destroy_5a9e(
                *__vector_layout_ef12::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ef12::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_f940 {
    #[inline]
    pub unsafe fn __Cr_dtor_c56e4(this: *mut Self) {
        vector_f940___destroy_vector::__Cr_call_11ae1(&mut vector_f940___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_feec1(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_c5fa_ptr(
            this,
            __vector_layout_d07f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_c5fa_ptr(this: *mut Self, __new_last: *mut unique_ptr_c5fa) {
        let mut soon_to_be_end = __vector_layout_d07f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_c5fa>>::destroy_a25b(
                *__vector_layout_d07f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_d07f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_e6d1 {
    #[inline]
    pub unsafe fn __Cr_dtor_8ca08(this: *mut Self) {
        vector_e6d1___destroy_vector::__Cr_call_e81d5(&mut vector_e6d1___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_1126e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr(
            this,
            __vector_layout_3852::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedMapSpaceAllocationThread,
    ) {
        let mut soon_to_be_end = __vector_layout_3852::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedMapSpaceAllocationThread>>::destroy_1e00(
                *__vector_layout_3852::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3852::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_c4de {
    #[inline]
    pub unsafe fn __Cr_dtor_1bd53(this: *mut Self) {
        vector_c4de___destroy_vector::__Cr_call_95c19(&mut vector_c4de___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_c2932(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr(
            this,
            __vector_layout_c4cb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedOldSpaceAllocationThread,
    ) {
        let mut soon_to_be_end = __vector_layout_c4cb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedOldSpaceAllocationThread>>::destroy_4d8c(
                *__vector_layout_c4cb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_c4cb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_1232 {
    #[inline]
    pub unsafe fn __Cr_dtor_865b8(this: *mut Self) {
        vector_1232___destroy_vector::__Cr_call_e657b(&mut vector_1232___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_9f87a(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_6b6d_ptr(
            this,
            __vector_layout_1ff6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_6b6d_ptr(this: *mut Self, __new_last: *mut unique_ptr_6b6d) {
        let mut soon_to_be_end = __vector_layout_1ff6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_6b6d>>::destroy_99c6(
                *__vector_layout_1ff6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1ff6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_f8b4 {
    #[inline]
    pub unsafe fn __Cr_dtor_358d4(this: *mut Self) {
        vector_f8b4___destroy_vector::__Cr_call_ecf16(&mut vector_f8b4___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_a9e2a(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_c1d7_ptr(
            this,
            __vector_layout_bf37::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_c1d7_ptr(this: *mut Self, __new_last: *mut unique_ptr_c1d7) {
        let mut soon_to_be_end = __vector_layout_bf37::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_c1d7>>::destroy_3405(
                *__vector_layout_bf37::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_bf37::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_1f53 {
    #[inline]
    pub unsafe fn __Cr_dtor_85c47(this: *mut Self) {
        vector_1f53___destroy_vector::__Cr_call_05575(&mut vector_1f53___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_dbd3a(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_b3bc_ptr(
            this,
            __vector_layout_de2b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_b3bc_ptr(this: *mut Self, __new_last: *mut unique_ptr_b3bc) {
        let mut soon_to_be_end = __vector_layout_de2b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_b3bc>>::destroy_4872(
                *__vector_layout_de2b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_de2b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_8ec1 {
    #[inline]
    pub unsafe fn __Cr_dtor_b2097(this: *mut Self) {
        vector_8ec1___destroy_vector::__Cr_call_1f5a5(&mut vector_8ec1___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_e5de8(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_TestingAssemblerBuffer_ptr(
            this,
            __vector_layout_12f9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_TestingAssemblerBuffer_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_TestingAssemblerBuffer,
    ) {
        let mut soon_to_be_end = __vector_layout_12f9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_TestingAssemblerBuffer>>::destroy_277f(
                *__vector_layout_12f9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_12f9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_2a20 {
    #[inline]
    pub unsafe fn __Cr_dtor_defb2(this: *mut Self) {
        vector_2a20___destroy_vector::__Cr_call_0aa96(&mut vector_2a20___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_0153e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr(
            this,
            __vector_layout_3f16::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_IsolateAllocatingThread,
    ) {
        let mut soon_to_be_end = __vector_layout_3f16::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_IsolateAllocatingThread>>::destroy_108a(
                *__vector_layout_3f16::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3f16::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_a57f {
    #[inline]
    pub unsafe fn __Cr_dtor_51339(this: *mut Self) {
        vector_a57f___destroy_vector::__Cr_call_d4ec7(&mut vector_a57f___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_a57f_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_8606::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<variant_CopyableAny_dc04>,
        >::select_on_container_copy_construction(
            *__vector_layout_8606::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_57ec(
            this,
            __vector_layout_8606::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_8606::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_variant_CopyableAny_dc04_ref(this: *mut Self, __x: *mut variant_CopyableAny_dc04) {
        Self::emplace_back_3f27(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_04709(this: *mut Self) {
        Self::__base_destruct_at_end_variant_CopyableAny_dc04_ptr(
            this,
            __vector_layout_8606::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_57ec(
        this: *mut Self,
        __first: *const variant_CopyableAny_dc04,
        __last: *const variant_CopyableAny_dc04,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_a57f___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_a57f___destroy_vector>(
            &raw mut guard,
            vector_a57f___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3a09(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_a57f___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_CopyableAny_dc04_ptr(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_dc04,
    ) {
        let mut soon_to_be_end = __vector_layout_8606::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::destroy_4710(
                *__vector_layout_8606::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_8606::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3a09(
        this: *mut Self,
        __first: *const variant_CopyableAny_dc04,
        __last: *const variant_CopyableAny_dc04,
        __n: usize,
    ) {
        let mut tx = vector_a57f__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_bf0f(
            __vector_layout_8606::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_596ae(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_CopyableAny_dc04>);
            __Cr___split_buffer_03b59::<variant_CopyableAny_dc04>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_8606::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_8606::__relocate___split_buffer_b68e_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3ec5(
        this: *mut Self,
        __args: *mut variant_CopyableAny_dc04,
    ) -> *mut variant_CopyableAny_dc04 {
        rt::local!(v, __Cr___split_buffer_03b59<variant_CopyableAny_dc04>);
        __Cr___split_buffer_03b59::<variant_CopyableAny_dc04>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8606::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d37c::end(v as *mut __split_buffer_size_layout_d37c);
        allocator_traits::<allocator<variant_CopyableAny_dc04>>::construct_cfb8(
            *__vector_layout_8606::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d37c::__set_sentinel(v as *mut __split_buffer_size_layout_d37c, end);
        __vector_layout_8606::__relocate___split_buffer_b68e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_3f27(
        this: *mut Self,
        __args: *mut variant_CopyableAny_dc04,
    ) -> *mut variant_CopyableAny_dc04 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::construct_cfb8(
                *__vector_layout_8606::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8606::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_8606::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_3ec5(this, __args);
        }
        __vector_layout_8606::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_27c8 {
    #[inline]
    pub unsafe fn __Cr_dtor_5db24(this: *mut Self) {
        vector_27c8___destroy_vector::__Cr_call_bc65f(&mut vector_27c8___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_27c8_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_3d20::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<variant_CopyableAny_f486>,
        >::select_on_container_copy_construction(
            *__vector_layout_3d20::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_ee75(
            this,
            __vector_layout_3d20::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_3d20::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_variant_CopyableAny_f486_ref(this: *mut Self, __x: *mut variant_CopyableAny_f486) {
        Self::emplace_back_442d(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c3e31(this: *mut Self) {
        Self::__base_destruct_at_end_variant_CopyableAny_f486_ptr(
            this,
            __vector_layout_3d20::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_ee75(
        this: *mut Self,
        __first: *const variant_CopyableAny_f486,
        __last: *const variant_CopyableAny_f486,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_27c8___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_27c8___destroy_vector>(
            &raw mut guard,
            vector_27c8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_b9f8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_27c8___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_CopyableAny_f486_ptr(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_f486,
    ) {
        let mut soon_to_be_end = __vector_layout_3d20::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_CopyableAny_f486>>::destroy_464b(
                *__vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3d20::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_b9f8(
        this: *mut Self,
        __first: *const variant_CopyableAny_f486,
        __last: *const variant_CopyableAny_f486,
        __n: usize,
    ) {
        let mut tx = vector_27c8__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_5425(
            __vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_f9c93(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_CopyableAny_f486>);
            __Cr___split_buffer_03b59::<variant_CopyableAny_f486>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_3d20::__relocate___split_buffer_26ff_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_1364(
        this: *mut Self,
        __args: *mut variant_CopyableAny_f486,
    ) -> *mut variant_CopyableAny_f486 {
        rt::local!(v, __Cr___split_buffer_03b59<variant_CopyableAny_f486>);
        __Cr___split_buffer_03b59::<variant_CopyableAny_f486>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1403::end(v as *mut __split_buffer_size_layout_1403);
        allocator_traits::<allocator<variant_CopyableAny_f486>>::construct_1d6a(
            *__vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1403::__set_sentinel(v as *mut __split_buffer_size_layout_1403, end);
        __vector_layout_3d20::__relocate___split_buffer_26ff_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_442d(
        this: *mut Self,
        __args: *mut variant_CopyableAny_f486,
    ) -> *mut variant_CopyableAny_f486 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_CopyableAny_f486>>::construct_1d6a(
                *__vector_layout_3d20::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3d20::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3d20::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_1364(this, __args);
        }
        __vector_layout_3d20::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_0d6f {
    #[inline]
    pub unsafe fn __Cr_dtor_05ef2(this: *mut Self) {
        vector_0d6f___destroy_vector::call(&mut vector_0d6f___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_0d6f_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_9015::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<variant_d3fa>>::select_on_container_copy_construction(
                *__vector_layout_9015::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_23f2(
            this,
            __vector_layout_9015::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_9015::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_variant_d3fa_ref(this: *mut Self, __x: *mut variant_d3fa) {
        Self::emplace_back_5cc4(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_794e5(this: *mut Self) {
        Self::__base_destruct_at_end_variant_d3fa_ptr(
            this,
            __vector_layout_9015::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_23f2(
        this: *mut Self,
        __first: *const variant_d3fa,
        __last: *const variant_d3fa,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_0d6f___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_0d6f___destroy_vector>(
            &raw mut guard,
            vector_0d6f___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_b637(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_0d6f___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_d3fa_ptr(this: *mut Self, __new_last: *mut variant_d3fa) {
        let mut soon_to_be_end = __vector_layout_9015::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_d3fa>>::destroy_7d62(
                *__vector_layout_9015::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_9015::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_b637(
        this: *mut Self,
        __first: *const variant_d3fa,
        __last: *const variant_d3fa,
        __n: usize,
    ) {
        let mut tx = vector_0d6f__ConstructTransaction::new(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0e16(
            __vector_layout_9015::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_86acf(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_d3fa>);
            __Cr___split_buffer_03b59::<variant_d3fa>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_9015::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_9015::__relocate___split_buffer_a26b_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_5c78(this: *mut Self, __args: *mut variant_d3fa) -> *mut variant_d3fa {
        rt::local!(v, __Cr___split_buffer_03b59<variant_d3fa>);
        __Cr___split_buffer_03b59::<variant_d3fa>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9015::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c930::end(v as *mut __split_buffer_size_layout_c930);
        allocator_traits::<allocator<variant_d3fa>>::construct_d5f8(
            *__vector_layout_9015::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c930::__set_sentinel(v as *mut __split_buffer_size_layout_c930, end);
        __vector_layout_9015::__relocate___split_buffer_a26b_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_5cc4(this: *mut Self, __args: *mut variant_d3fa) -> *mut variant_d3fa {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_d3fa>>::construct_d5f8(
                *__vector_layout_9015::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9015::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_9015::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_5c78(this, __args);
        }
        __vector_layout_9015::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_1f82 {
    #[inline]
    pub unsafe fn __Cr_dtor_25140(this: *mut Self) {
        vector_1f82___destroy_vector::call(&mut vector_1f82___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_1f82_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_0cd9::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<variant_e1d0>>::select_on_container_copy_construction(
                *__vector_layout_0cd9::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_6066(
            this,
            __vector_layout_0cd9::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_0cd9::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_variant_e1d0_ref(this: *mut Self, __x: *mut variant_e1d0) {
        Self::emplace_back_1b41(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_8b3b6(this: *mut Self) {
        Self::__base_destruct_at_end_variant_e1d0_ptr(
            this,
            __vector_layout_0cd9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_6066(
        this: *mut Self,
        __first: *const variant_e1d0,
        __last: *const variant_e1d0,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_1f82___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_1f82___destroy_vector>(
            &raw mut guard,
            vector_1f82___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_dc18(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_1f82___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_e1d0_ptr(this: *mut Self, __new_last: *mut variant_e1d0) {
        let mut soon_to_be_end = __vector_layout_0cd9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_e1d0>>::destroy_c2e8(
                *__vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0cd9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_dc18(
        this: *mut Self,
        __first: *const variant_e1d0,
        __last: *const variant_e1d0,
        __n: usize,
    ) {
        let mut tx = vector_1f82__ConstructTransaction::new(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_48ec(
            __vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_469d8(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_e1d0>);
            __Cr___split_buffer_03b59::<variant_e1d0>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_0cd9::__relocate___split_buffer_d1d7_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_37a4(this: *mut Self, __args: *mut variant_e1d0) -> *mut variant_e1d0 {
        rt::local!(v, __Cr___split_buffer_03b59<variant_e1d0>);
        __Cr___split_buffer_03b59::<variant_e1d0>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7195::end(v as *mut __split_buffer_size_layout_7195);
        allocator_traits::<allocator<variant_e1d0>>::construct_a3a2(
            *__vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7195::__set_sentinel(v as *mut __split_buffer_size_layout_7195, end);
        __vector_layout_0cd9::__relocate___split_buffer_d1d7_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_1b41(this: *mut Self, __args: *mut variant_e1d0) -> *mut variant_e1d0 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_e1d0>>::construct_a3a2(
                *__vector_layout_0cd9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0cd9::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0cd9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_37a4(this, __args);
        }
        __vector_layout_0cd9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_743c {
    #[inline]
    pub unsafe fn __Cr_dtor_abefe(this: *mut Self) {
        vector_743c___destroy_vector::__Cr_call_73123(&mut vector_743c___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_743c_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_43a6::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<variant_00fe>>::select_on_container_copy_construction(
                *__vector_layout_43a6::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_6136(
            this,
            __vector_layout_43a6::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_43a6::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_variant_00fe_ref(this: *mut Self, __x: *mut variant_00fe) {
        Self::emplace_back_d65d(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_bba98(this: *mut Self) {
        Self::__base_destruct_at_end_variant_00fe_ptr(
            this,
            __vector_layout_43a6::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_6136(
        this: *mut Self,
        __first: *const variant_00fe,
        __last: *const variant_00fe,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_743c___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_743c___destroy_vector>(
            &raw mut guard,
            vector_743c___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_af4e(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_743c___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_00fe_ptr(this: *mut Self, __new_last: *mut variant_00fe) {
        let mut soon_to_be_end = __vector_layout_43a6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_00fe>>::destroy_e9cd(
                *__vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_43a6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_af4e(
        this: *mut Self,
        __first: *const variant_00fe,
        __last: *const variant_00fe,
        __n: usize,
    ) {
        let mut tx = vector_743c__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_2b64(
            __vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_9399d(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<variant_00fe>);
            __Cr___split_buffer_03b59::<variant_00fe>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_43a6::__relocate___split_buffer_2186_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_1a3a(this: *mut Self, __args: *mut variant_00fe) -> *mut variant_00fe {
        rt::local!(v, __Cr___split_buffer_03b59<variant_00fe>);
        __Cr___split_buffer_03b59::<variant_00fe>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1e9b::end(v as *mut __split_buffer_size_layout_1e9b);
        allocator_traits::<allocator<variant_00fe>>::construct_9bc9(
            *__vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1e9b::__set_sentinel(v as *mut __split_buffer_size_layout_1e9b, end);
        __vector_layout_43a6::__relocate___split_buffer_2186_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_d65d(this: *mut Self, __args: *mut variant_00fe) -> *mut variant_00fe {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<variant_00fe>>::construct_9bc9(
                *__vector_layout_43a6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_43a6::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_43a6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_1a3a(this, __args);
        }
        __vector_layout_43a6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_6557 {
    #[inline]
    pub unsafe fn __Cr_dtor_e4f21(this: *mut Self) {
        vector_6557___destroy_vector::__Cr_call_06e3f(&mut vector_6557___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_2d529(this: *mut Self) {
        Self::__base_destruct_at_end_variant_FunctionType_a37b_ptr(
            this,
            __vector_layout_6355::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_variant_FunctionType_a37b_ptr(
        this: *mut Self,
        __new_last: *mut variant_FunctionType_a37b,
    ) {
        let mut soon_to_be_end = __vector_layout_6355::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<variant_FunctionType_a37b>>::destroy_72fe(
                *__vector_layout_6355::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_6355::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_95143(this: *mut Self) {
        vector_vector_Value___destroy_vector::__Cr_call_0f37c(&mut vector_vector_Value___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_123c8(this: *mut Self) {
        Self::__base_destruct_at_end_vector_Value_ptr(
            this,
            __vector_layout_vector_Value_3c1e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_Value_ptr(this: *mut Self, __new_last: *mut __Cr_vector_Value_e452e) {
        let mut soon_to_be_end = __vector_layout_vector_Value_3c1e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_vector_Value_e452e>>::destroy_vector_Value_0(
                *__vector_layout_vector_Value_3c1e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_Value_3c1e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_SourceModuleSpec {
    #[inline]
    pub unsafe fn __Cr_dtor_61a70(this: *mut Self) {
        vector_vector_SourceModuleSpec___destroy_vector::__Cr_call_2562a(
            &mut vector_vector_SourceModuleSpec___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_f88bb(this: *mut Self) {
        Self::__base_destruct_at_end_vector_SourceModuleSpec_ptr(
            this,
            __vector_layout_4341::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_SourceModuleSpec_ptr(
        this: *mut Self,
        __new_last: *mut vector_SourceModuleSpec,
    ) {
        let mut soon_to_be_end = __vector_layout_4341::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_SourceModuleSpec>>::destroy_vector_SourceModuleSpec_0(
                *__vector_layout_4341::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_4341::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_12199(this: *mut Self) {
        vector_vector_Module___destroy_vector::__Cr_call_fa9fb(&mut vector_vector_Module___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3625d(this: *mut Self) {
        Self::__base_destruct_at_end_vector_Module_ptr(
            this,
            __vector_layout_vector_Module_a9f9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_Module_ptr(this: *mut Self, __new_last: *mut vector_Module) {
        let mut soon_to_be_end = __vector_layout_vector_Module_a9f9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_Module>>::destroy_vector_Module_0(
                *__vector_layout_vector_Module_a9f9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_Module_a9f9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_RecursionGroup {
    #[inline]
    pub unsafe fn __Cr_dtor_a21e6(this: *mut Self) {
        vector_vector_RecursionGroup___destroy_vector::__Cr_call_f6c06(
            &mut vector_vector_RecursionGroup___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_0b613(this: *mut Self) {
        Self::__base_destruct_at_end_vector_RecursionGroup_ptr(
            this,
            __vector_layout_2f73::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_RecursionGroup_ptr(
        this: *mut Self,
        __new_last: *mut vector_RecursionGroup,
    ) {
        let mut soon_to_be_end = __vector_layout_2f73::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_RecursionGroup>>::destroy_vector_RecursionGroup_0(
                *__vector_layout_2f73::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_2f73::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_SubType {
    #[inline]
    pub unsafe fn __Cr_dtor_70824(this: *mut Self) {
        vector_vector_SubType___destroy_vector::__Cr_call_ee829(&mut vector_vector_SubType___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_17059(this: *mut Self) {
        Self::__base_destruct_at_end_vector_SubType_ptr(
            this,
            __vector_layout_vector_SubType_0da3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_SubType_ptr(this: *mut Self, __new_last: *mut vector_SubType) {
        let mut soon_to_be_end = __vector_layout_vector_SubType_0da3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_SubType>>::destroy_vector_SubType_0(
                *__vector_layout_vector_SubType_0da3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_SubType_0da3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Matcher_string_ref {
    #[inline]
    pub unsafe fn __Cr_dtor_f8a6f(this: *mut Self) {
        vector_Matcher_string_ref___destroy_vector::__Cr_call_946d9(
            &mut vector_Matcher_string_ref___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_Matcher_string_ref_ref(this: *mut Self, __x: *mut Matcher_string_ref) {
        Self::emplace_back_Matcher_string_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_09836(this: *mut Self) {
        Self::__base_destruct_at_end_Matcher_string_ref_ptr(
            this,
            __vector_layout_b7d3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Matcher_string_ref_ptr(this: *mut Self, __new_last: *mut Matcher_string_ref) {
        let mut soon_to_be_end = __vector_layout_b7d3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Matcher_string_ref>>::destroy_Matcher_string_ref_0(
                *__vector_layout_b7d3::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_b7d3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_19126(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<Matcher_string_ref>);
            __Cr___split_buffer_03b59::<Matcher_string_ref>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_b7d3::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_b7d3::__relocate___split_buffer_c728_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_string_ref(
        this: *mut Self,
        __args: *mut Matcher_string_ref,
    ) -> *mut Matcher_string_ref {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher_string_ref>);
        __Cr___split_buffer_03b59::<Matcher_string_ref>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b7d3::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6846::end(v as *mut __split_buffer_size_layout_6846);
        allocator_traits::<allocator<Matcher_string_ref>>::construct_6d2c(
            *__vector_layout_b7d3::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6846::__set_sentinel(v as *mut __split_buffer_size_layout_6846, end);
        __vector_layout_b7d3::__relocate___split_buffer_c728_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_string_ref(
        this: *mut Self,
        __args: *mut Matcher_string_ref,
    ) -> *mut Matcher_string_ref {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Matcher_string_ref>>::construct_6d2c(
                *__vector_layout_b7d3::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b7d3::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b7d3::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_string_ref(this, __args);
        }
        __vector_layout_b7d3::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ModuleGraphSpec {
    #[inline]
    pub unsafe fn __Cr_dtor_b5a98(this: *mut Self) {
        vector_ModuleGraphSpec___destroy_vector::__Cr_call_9c0c5(&mut vector_ModuleGraphSpec___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_775cc(this: *mut Self) {
        Self::__base_destruct_at_end_ModuleGraphSpec_ptr(
            this,
            __vector_layout_ModuleGraphSpec_d10f::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ModuleGraphSpec_ptr(this: *mut Self, __new_last: *mut ModuleGraphSpec) {
        let mut soon_to_be_end = __vector_layout_ModuleGraphSpec_d10f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ModuleGraphSpec>>::destroy_ModuleGraphSpec_0(
                *__vector_layout_ModuleGraphSpec_d10f::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ModuleGraphSpec_d10f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_SourceModuleSpec {
    #[inline]
    pub unsafe fn __Cr_dtor_7d18b(this: *mut Self) {
        vector_SourceModuleSpec___destroy_vector::__Cr_call_dc814(&mut vector_SourceModuleSpec___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_SourceModuleSpec(this: *mut Self, __args: *mut SourceModuleSpec) {
        let mut tx = vector_SourceModuleSpec__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(
            *__vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_SourceModuleSpec_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const SourceModuleSpec>,
        __x: *mut SourceModuleSpec,
    ) -> __wrap_iter<*mut SourceModuleSpec> {
        Self::emplace_SourceModuleSpec(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_9acea(this: *mut Self) {
        Self::__base_destruct_at_end_SourceModuleSpec_ptr(
            this,
            __vector_layout_SourceModuleSpec_9c22::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SourceModuleSpec_ptr(this: *mut Self, __new_last: *mut SourceModuleSpec) {
        let mut soon_to_be_end = __vector_layout_SourceModuleSpec_9c22::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<SourceModuleSpec>>::destroy_SourceModuleSpec_0(
                *__vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SourceModuleSpec_9c22::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_SourceModuleSpec_ptr(
        this: *mut Self,
        __from_s: *mut SourceModuleSpec,
        __from_e: *mut SourceModuleSpec,
        __to: *mut SourceModuleSpec,
    ) {
        let old_last = __vector_layout_SourceModuleSpec_9c22::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_SourceModuleSpec__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(
                    *__vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_6788(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_SourceModuleSpec(
        this: *mut Self,
        __position: __wrap_iter<*const SourceModuleSpec>,
        __args: *mut SourceModuleSpec,
    ) -> __wrap_iter<*mut SourceModuleSpec> {
        let mut p = __vector_layout_SourceModuleSpec_9c22::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<SourceModuleSpec>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_SourceModuleSpec_9c22::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_SourceModuleSpec(this, __args);
            } else {
                rt::local!(tmp, __temp_value<SourceModuleSpec>);
                __temp_value::<SourceModuleSpec>::ctor_SourceModuleSpec(
                    tmp,
                    __vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_SourceModuleSpec_ptr(this, p, end, p.add(1));
                SourceModuleSpec::op_assign(p, __temp_value::<SourceModuleSpec>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<SourceModuleSpec>);
            __Cr___split_buffer_03b59::<SourceModuleSpec>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_SourceModuleSpec_9c22::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_SourceModuleSpec_9c22::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<SourceModuleSpec>::emplace_back_SourceModuleSpec(v, __args);
            p = __vector_layout_SourceModuleSpec_9c22::__relocate_with_pivot___split_buffer_SourceModuleSpec_ebf9_ref(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_SnapshotSourceScopeData {
    #[inline]
    pub unsafe fn __Cr_dtor_2a7d9(this: *mut Self) {
        vector_SnapshotSourceScopeData___destroy_vector::__Cr_call_1c58c(
            &mut vector_SnapshotSourceScopeData___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_SnapshotSourceScopeData_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_SnapshotSourceScopeData_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_SnapshotSourceScopeData_ref(this: *mut Self, __x: *mut SnapshotSourceScopeData) {
        Self::emplace_back_SnapshotSourceScopeData(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ab720(this: *mut Self) {
        Self::__base_destruct_at_end_SnapshotSourceScopeData_ptr(
            this,
            __vector_layout_a0bf::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SnapshotSourceScopeData_ptr(
        this: *mut Self,
        __new_last: *mut SnapshotSourceScopeData,
    ) {
        let mut soon_to_be_end = __vector_layout_a0bf::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<SnapshotSourceScopeData>>::destroy_SnapshotSourceScopeData_0(
                *__vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a0bf::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_2c100(this: *mut Self) {
        if !__vector_layout_a0bf::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_ab720(this);
            allocator_traits::<allocator<SnapshotSourceScopeData>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a0bf::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_a0bf::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_SnapshotSourceScopeData_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_2c100(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_a0bf::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_db69a(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<SnapshotSourceScopeData>);
            __Cr___split_buffer_03b59::<SnapshotSourceScopeData>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_a0bf::__relocate___split_buffer_abc4_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_SnapshotSourceScopeData(
        this: *mut Self,
        __args: *mut SnapshotSourceScopeData,
    ) -> *mut SnapshotSourceScopeData {
        rt::local!(v, __Cr___split_buffer_03b59<SnapshotSourceScopeData>);
        __Cr___split_buffer_03b59::<SnapshotSourceScopeData>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_bdf2::end(v as *mut __split_buffer_size_layout_bdf2);
        allocator_traits::<allocator<SnapshotSourceScopeData>>::construct_786d(
            *__vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_bdf2::__set_sentinel(v as *mut __split_buffer_size_layout_bdf2, end);
        __vector_layout_a0bf::__relocate___split_buffer_abc4_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_SnapshotSourceScopeData(
        this: *mut Self,
        __args: *mut SnapshotSourceScopeData,
    ) -> *mut SnapshotSourceScopeData {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SnapshotSourceScopeData>>::construct_786d(
                *__vector_layout_a0bf::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a0bf::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_a0bf::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_SnapshotSourceScopeData(this, __args);
        }
        __vector_layout_a0bf::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_VariableDefinition {
    #[inline]
    pub unsafe fn __Cr_dtor_e7161(this: *mut Self) {
        vector_VariableDefinition___destroy_vector::__Cr_call_e8e78(
            &mut vector_VariableDefinition___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_VariableDefinition_ref(this: *mut Self, __x: *mut VariableDefinition) {
        Self::emplace_back_VariableDefinition(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_c3449(this: *mut Self) {
        Self::__base_destruct_at_end_VariableDefinition_ptr(
            this,
            __vector_layout_91fb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_VariableDefinition_ptr(this: *mut Self, __new_last: *mut VariableDefinition) {
        let mut soon_to_be_end = __vector_layout_91fb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VariableDefinition>>::destroy_VariableDefinition_0(
                *__vector_layout_91fb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_91fb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_bf8a9(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<VariableDefinition>);
            __Cr___split_buffer_03b59::<VariableDefinition>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_91fb::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_91fb::__relocate___split_buffer_ec1a_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_VariableDefinition(
        this: *mut Self,
        __args: *mut VariableDefinition,
    ) -> *mut VariableDefinition {
        rt::local!(v, __Cr___split_buffer_03b59<VariableDefinition>);
        __Cr___split_buffer_03b59::<VariableDefinition>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_91fb::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6d1e::end(v as *mut __split_buffer_size_layout_6d1e);
        allocator_traits::<allocator<VariableDefinition>>::construct_4598(
            *__vector_layout_91fb::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6d1e::__set_sentinel(v as *mut __split_buffer_size_layout_6d1e, end);
        __vector_layout_91fb::__relocate___split_buffer_ec1a_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_VariableDefinition(
        this: *mut Self,
        __args: *mut VariableDefinition,
    ) -> *mut VariableDefinition {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VariableDefinition>>::construct_4598(
                *__vector_layout_91fb::__alloc(&raw mut (*this).__layout_),
                __vector_layout_91fb::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_91fb::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_VariableDefinition(this, __args);
        }
        __vector_layout_91fb::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_GoldenCase {
    #[inline]
    pub unsafe fn __Cr_dtor_c1987(this: *mut Self) {
        vector_GoldenCase___destroy_vector::__Cr_call_bacdc(&mut vector_GoldenCase___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_38511(this: *mut Self) {
        Self::__base_destruct_at_end_GoldenCase_ptr(
            this,
            __vector_layout_GoldenCase_allocator_GoldenCase::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_GoldenCase_ptr(this: *mut Self, __new_last: *mut GoldenCase) {
        let mut soon_to_be_end = __vector_layout_GoldenCase_allocator_GoldenCase::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<GoldenCase>>::destroy_GoldenCase_0(
                *__vector_layout_GoldenCase_allocator_GoldenCase::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_GoldenCase_allocator_GoldenCase::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_string_ref_i32_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut i32,
    ) -> *mut GoldenCase {
        rt::local!(v, __Cr___split_buffer_03b59<GoldenCase>);
        __Cr___split_buffer_03b59::<GoldenCase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_GoldenCase_allocator_GoldenCase::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7163::end(v as *mut __split_buffer_size_layout_7163);
        allocator_traits::<allocator<GoldenCase>>::construct_GoldenCase_0fba(
            *__vector_layout_GoldenCase_allocator_GoldenCase::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_7163::__set_sentinel(v as *mut __split_buffer_size_layout_7163, end);
        __vector_layout_GoldenCase_allocator_GoldenCase::__relocate___split_buffer_GoldenCase_3e72_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_ref_string_ref_i32_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut i32,
    ) -> *mut GoldenCase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GoldenCase>>::construct_GoldenCase_0fba(
                *__vector_layout_GoldenCase_allocator_GoldenCase::__alloc(&raw mut (*this).__layout_),
                __vector_layout_GoldenCase_allocator_GoldenCase::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_GoldenCase_allocator_GoldenCase::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_string_ref_i32_ref(this, __args, __args_2, __args_3);
        }
        __vector_layout_GoldenCase_allocator_GoldenCase::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BreakPoint {
    #[inline]
    pub unsafe fn __Cr_dtor_ce9ca(this: *mut Self) {
        vector_BreakPoint___destroy_vector::__Cr_call_50f44(&mut vector_BreakPoint___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_BreakPoint(this: *mut Self, __il: initializer_list<BreakHandler_BreakPoint>) {
        (*this).__layout_ = __vector_layout_BreakPoint_allocator_BreakPoint::new();
        Self::__init_with_size_07b0(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_dfe77(this: *mut Self) {
        Self::__base_destruct_at_end_BreakPoint_ptr(
            this,
            __vector_layout_BreakPoint_allocator_BreakPoint::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_07b0(
        this: *mut Self,
        __first: *const BreakHandler_BreakPoint,
        __last: *const BreakHandler_BreakPoint,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_BreakPoint___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_BreakPoint___destroy_vector>(
            &raw mut guard,
            vector_BreakPoint___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_06c8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_BreakPoint___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BreakPoint_ptr(this: *mut Self, __new_last: *mut BreakHandler_BreakPoint) {
        let mut soon_to_be_end = __vector_layout_BreakPoint_allocator_BreakPoint::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BreakHandler_BreakPoint>>::destroy_BreakPoint_0(
                *__vector_layout_BreakPoint_allocator_BreakPoint::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BreakPoint_allocator_BreakPoint::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_06c8(
        this: *mut Self,
        __first: *const BreakHandler_BreakPoint,
        __last: *const BreakHandler_BreakPoint,
        __n: usize,
    ) {
        let mut tx = vector_BreakPoint__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0a47(
            __vector_layout_BreakPoint_allocator_BreakPoint::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_BreakpointValues {
    #[inline]
    pub unsafe fn __Cr_dtor_69e8b(this: *mut Self) {
        vector_BreakpointValues___destroy_vector::__Cr_call_bd10d(&mut vector_BreakpointValues___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_BreakpointValues(
        this: *mut Self,
        __il: initializer_list<CollectValuesBreakHandler_BreakpointValues>,
    ) {
        (*this).__layout_ = __vector_layout_BreakpointValues_2879::new();
        Self::__init_with_size_ac48(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_6aff6(this: *mut Self) {
        Self::__base_destruct_at_end_BreakpointValues_ptr(
            this,
            __vector_layout_BreakpointValues_2879::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_ac48(
        this: *mut Self,
        __first: *const CollectValuesBreakHandler_BreakpointValues,
        __last: *const CollectValuesBreakHandler_BreakpointValues,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_BreakpointValues___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_BreakpointValues___destroy_vector>(
            &raw mut guard,
            vector_BreakpointValues___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_9a84(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_BreakpointValues___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BreakpointValues_ptr(
        this: *mut Self,
        __new_last: *mut CollectValuesBreakHandler_BreakpointValues,
    ) {
        let mut soon_to_be_end = __vector_layout_BreakpointValues_2879::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<CollectValuesBreakHandler_BreakpointValues>>::destroy_BreakpointValues_0(
                *__vector_layout_BreakpointValues_2879::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BreakpointValues_2879::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_9a84(
        this: *mut Self,
        __first: *const CollectValuesBreakHandler_BreakpointValues,
        __last: *const CollectValuesBreakHandler_BreakpointValues,
        __n: usize,
    ) {
        let mut tx = vector_BreakpointValues__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_1cf1(
            __vector_layout_BreakpointValues_2879::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_DebugSideTableEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_c64ec(this: *mut Self) {
        vector_DebugSideTableEntry___destroy_vector::__Cr_call_db814(
            &mut vector_DebugSideTableEntry___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_DebugSideTableEntry(
        this: *mut Self,
        __il: initializer_list<DebugSideTableEntry>,
    ) {
        (*this).__layout_ = __vector_layout_2a6d::new();
        Self::__init_with_size_a67e(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_22d53(this: *mut Self) {
        Self::__base_destruct_at_end_DebugSideTableEntry_ptr(
            this,
            __vector_layout_2a6d::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_a67e(
        this: *mut Self,
        __first: *const DebugSideTableEntry,
        __last: *const DebugSideTableEntry,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_DebugSideTableEntry___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_DebugSideTableEntry___destroy_vector>(
            &raw mut guard,
            vector_DebugSideTableEntry___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_a0eb(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_DebugSideTableEntry___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_DebugSideTableEntry_ptr(
        this: *mut Self,
        __new_last: *mut DebugSideTableEntry,
    ) {
        let mut soon_to_be_end = __vector_layout_2a6d::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DebugSideTableEntry>>::destroy_DebugSideTableEntry_0(
                *__vector_layout_2a6d::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_2a6d::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_a0eb(
        this: *mut Self,
        __first: *const DebugSideTableEntry,
        __last: *const DebugSideTableEntry,
        __n: usize,
    ) {
        let mut tx = vector_DebugSideTableEntry__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_f9c5(
            __vector_layout_2a6d::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_vector_Value(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut DebugSideTableEntry {
        rt::local!(v, __Cr___split_buffer_03b59<DebugSideTableEntry>);
        __Cr___split_buffer_03b59::<DebugSideTableEntry>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_2a6d::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cd98::end(v as *mut __split_buffer_size_layout_cd98);
        allocator_traits::<allocator<DebugSideTableEntry>>::construct_0052(
            *__vector_layout_2a6d::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_cd98::__set_sentinel(v as *mut __split_buffer_size_layout_cd98, end);
        __vector_layout_2a6d::__relocate___split_buffer_2a9d_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_vector_Value(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut __Cr_vector_Value_ee7f6,
    ) -> *mut DebugSideTableEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DebugSideTableEntry>>::construct_0052(
                *__vector_layout_2a6d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_2a6d::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                __args_2,
            );
            __vector_layout_2a6d::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_vector_Value(this, __args, __args_2);
        }
        __vector_layout_2a6d::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_FunctionType {
    #[inline]
    pub unsafe fn __Cr_dtor_a0e1c(this: *mut Self) {
        vector_FunctionType___destroy_vector::__Cr_call_18486(&mut vector_FunctionType___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_3cc10(this: *mut Self) {
        Self::__base_destruct_at_end_FunctionType_ptr(
            this,
            __vector_layout_FunctionType_0beb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_FunctionType_ptr(this: *mut Self, __new_last: *mut FunctionType) {
        let mut soon_to_be_end = __vector_layout_FunctionType_0beb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<FunctionType>>::destroy_FunctionType_0(
                *__vector_layout_FunctionType_0beb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_FunctionType_0beb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_b6134(this: *mut Self) {
        vector_Module___destroy_vector::__Cr_call_c53f8(&mut vector_Module___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Module(this: *mut Self, __args: *mut Module) {
        let mut tx = vector_Module__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<Module>>::construct_Module_Module_0(
            *__vector_layout_Module_allocator_Module::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_Module_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const Module>,
        __x: *mut Module,
    ) -> __wrap_iter<*mut Module> {
        Self::emplace_Module(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_72918(this: *mut Self) {
        Self::__base_destruct_at_end_Module_ptr(
            this,
            __vector_layout_Module_allocator_Module::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Module_ptr(this: *mut Self, __new_last: *mut Module) {
        let mut soon_to_be_end = __vector_layout_Module_allocator_Module::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Module>>::destroy_Module_0(
                *__vector_layout_Module_allocator_Module::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Module_allocator_Module::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __move_range_Module_ptr(
        this: *mut Self,
        __from_s: *mut Module,
        __from_e: *mut Module,
        __to: *mut Module,
    ) {
        let old_last = __vector_layout_Module_allocator_Module::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_Module__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<Module>>::construct_Module_Module_0(
                    *__vector_layout_Module_allocator_Module::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Module_ptr_Module_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_Module(
        this: *mut Self,
        __position: __wrap_iter<*const Module>,
        __args: *mut Module,
    ) -> __wrap_iter<*mut Module> {
        let mut p = __vector_layout_Module_allocator_Module::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Module>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_Module_allocator_Module::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_Module(this, __args);
            } else {
                rt::local!(tmp, __temp_value<Module>);
                __temp_value::<Module>::ctor_Module(
                    tmp,
                    __vector_layout_Module_allocator_Module::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_Module_ptr(this, p, end, p.add(1));
                Module::op_assign(p, __temp_value::<Module>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<Module>);
            __Cr___split_buffer_03b59::<Module>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_Module_allocator_Module::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_Module_allocator_Module::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<Module>::emplace_back_Module(v, __args);
            p = __vector_layout_Module_allocator_Module::__relocate_with_pivot___split_buffer_Module_6210_ref(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_RecursionGroup {
    #[inline]
    pub unsafe fn __Cr_dtor_94404(this: *mut Self) {
        vector_RecursionGroup___destroy_vector::__Cr_call_a1ffe(&mut vector_RecursionGroup___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_RecursionGroup_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_RecursionGroup_f360::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<RecursionGroup>>::select_on_container_copy_construction(
                *__vector_layout_RecursionGroup_f360::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_ed87(
            this,
            __vector_layout_RecursionGroup_f360::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_RecursionGroup_f360::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_RecursionGroup_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_RecursionGroup_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_RecursionGroup(this: *mut Self, __args: *mut RecursionGroup) {
        let mut tx = vector_RecursionGroup__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
            *__vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_RecursionGroup_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const RecursionGroup>,
        __x: *mut RecursionGroup,
    ) -> __wrap_iter<*mut RecursionGroup> {
        Self::emplace_RecursionGroup(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_6c55a(this: *mut Self) {
        Self::__base_destruct_at_end_RecursionGroup_ptr(
            this,
            __vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_ed87(
        this: *mut Self,
        __first: *const RecursionGroup,
        __last: *const RecursionGroup,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_RecursionGroup___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_RecursionGroup___destroy_vector>(
            &raw mut guard,
            vector_RecursionGroup___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_856a(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_RecursionGroup___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_RecursionGroup_ptr(this: *mut Self, __new_last: *mut RecursionGroup) {
        let mut soon_to_be_end = __vector_layout_RecursionGroup_f360::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<RecursionGroup>>::destroy_RecursionGroup_0(
                *__vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_RecursionGroup_f360::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_2c117(this: *mut Self) {
        if !__vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_6c55a(this);
            allocator_traits::<allocator<RecursionGroup>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
                __vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_RecursionGroup_f360::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_856a(
        this: *mut Self,
        __first: *const RecursionGroup,
        __last: *const RecursionGroup,
        __n: usize,
    ) {
        let mut tx = vector_RecursionGroup__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_3e8d(
            __vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_RecursionGroup_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_2c117(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_RecursionGroup_f360::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __move_range_RecursionGroup_ptr(
        this: *mut Self,
        __from_s: *mut RecursionGroup,
        __from_e: *mut RecursionGroup,
        __to: *mut RecursionGroup,
    ) {
        let old_last = __vector_layout_RecursionGroup_f360::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector_RecursionGroup__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
                    *__vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_6a4a(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_RecursionGroup(
        this: *mut Self,
        __position: __wrap_iter<*const RecursionGroup>,
        __args: *mut RecursionGroup,
    ) -> __wrap_iter<*mut RecursionGroup> {
        let mut p = __vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<RecursionGroup>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_RecursionGroup_f360::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_RecursionGroup(this, __args);
            } else {
                rt::local!(tmp, __temp_value<RecursionGroup>);
                __temp_value::<RecursionGroup>::ctor_RecursionGroup(
                    tmp,
                    __vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_RecursionGroup_ptr(this, p, end, p.add(1));
                RecursionGroup::op_assign(p, __temp_value::<RecursionGroup>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<RecursionGroup>);
            __Cr___split_buffer_03b59::<RecursionGroup>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_RecursionGroup_f360::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_RecursionGroup_f360::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<RecursionGroup>::emplace_back_RecursionGroup(v, __args);
            p = __vector_layout_RecursionGroup_f360::__relocate_with_pivot___split_buffer_RecursionGroup_aaa8_ref(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_StructType {
    #[inline]
    pub unsafe fn __Cr_dtor_23bb9(this: *mut Self) {
        vector_StructType___destroy_vector::__Cr_call_9a0e5(&mut vector_StructType___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_125c0(this: *mut Self) {
        Self::__base_destruct_at_end_StructType_ptr(
            this,
            __vector_layout_StructType_allocator_StructType::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_StructType_ptr(this: *mut Self, __new_last: *mut StructType) {
        let mut soon_to_be_end = __vector_layout_StructType_allocator_StructType::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<StructType>>::destroy_StructType_0(
                *__vector_layout_StructType_allocator_StructType::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_StructType_allocator_StructType::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_SubType {
    #[inline]
    pub unsafe fn __Cr_dtor_52a82(this: *mut Self) {
        vector_SubType___destroy_vector::__Cr_call_3185d(&mut vector_SubType___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_SubType_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_SubType_allocator_SubType::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<SubType>>::select_on_container_copy_construction(
                *__vector_layout_SubType_allocator_SubType::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_1008(
            this,
            __vector_layout_SubType_allocator_SubType::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_SubType_allocator_SubType::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_SubType_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_SubType_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_SubType(this: *mut Self, __args: *mut SubType) {
        let mut tx = vector_SubType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(
            *__vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_SubType_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const SubType>,
        __x: *mut SubType,
    ) -> __wrap_iter<*mut SubType> {
        Self::emplace_SubType(this, __position, __x)
    }

    #[inline]
    pub unsafe fn __Cr_clear_0106d(this: *mut Self) {
        Self::__base_destruct_at_end_SubType_ptr(
            this,
            __vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_1008(this: *mut Self, __first: *const SubType, __last: *const SubType, __n: usize) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_SubType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_SubType___destroy_vector>(
            &raw mut guard,
            vector_SubType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_05c8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_SubType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SubType_ptr(this: *mut Self, __new_last: *mut SubType) {
        let mut soon_to_be_end = __vector_layout_SubType_allocator_SubType::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<SubType>>::destroy_SubType_0(
                *__vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_SubType_allocator_SubType::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_30c57(this: *mut Self) {
        if !__vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_0106d(this);
            allocator_traits::<allocator<SubType>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_SubType_allocator_SubType::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_05c8(
        this: *mut Self,
        __first: *const SubType,
        __last: *const SubType,
        __n: usize,
    ) {
        let mut tx = vector_SubType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_e5c6(
            __vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_SubType_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_30c57(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_SubType_allocator_SubType::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __move_range_SubType_ptr(
        this: *mut Self,
        __from_s: *mut SubType,
        __from_e: *mut SubType,
        __to: *mut SubType,
    ) {
        let old_last = __vector_layout_SubType_allocator_SubType::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_SubType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(
                    *__vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_SubType_ptr_SubType_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_SubType(
        this: *mut Self,
        __position: __wrap_iter<*const SubType>,
        __args: *mut SubType,
    ) -> __wrap_iter<*mut SubType> {
        let mut p = __vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<SubType>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_SubType_allocator_SubType::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_SubType(this, __args);
            } else {
                rt::local!(tmp, __temp_value<SubType>);
                __temp_value::<SubType>::ctor_SubType(
                    tmp,
                    __vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_SubType_ptr(this, p, end, p.add(1));
                SubType::op_assign(p, __temp_value::<SubType>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<SubType>);
            __Cr___split_buffer_03b59::<SubType>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_SubType_allocator_SubType::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_SubType_allocator_SubType::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<SubType>::emplace_back_SubType(v, __args);
            p = __vector_layout_SubType_allocator_SubType::__relocate_with_pivot___split_buffer_SubType_0904_ref(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_vector_list_ElementOfImplCorpusType_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_f549::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<list_ElementOfImplCorpusType>,
        >::select_on_container_copy_construction(
            *__vector_layout_f549::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_ce0a(
            this,
            __vector_layout_f549::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f549::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_ce0a(
        this: *mut Self,
        __first: *const list_ElementOfImplCorpusType,
        __last: *const list_ElementOfImplCorpusType,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_list_ElementOfImplCorpusType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_list_ElementOfImplCorpusType___destroy_vector>(
            &raw mut guard,
            vector_list_ElementOfImplCorpusType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_8b4e(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_list_ElementOfImplCorpusType___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_8b4e(
        this: *mut Self,
        __first: *const list_ElementOfImplCorpusType,
        __last: *const list_ElementOfImplCorpusType,
        __n: usize,
    ) {
        let mut tx = vector_list_ElementOfImplCorpusType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_d8a9(
            __vector_layout_f549::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_list_i32 {
    #[inline]
    pub unsafe fn ctor_vector_list_i32_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_list_i32_allocator_list_i32::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<list_i32>>::select_on_container_copy_construction(
                *__vector_layout_list_i32_allocator_list_i32::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_1cac(
            this,
            __vector_layout_list_i32_allocator_list_i32::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_list_i32_allocator_list_i32::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_1cac(
        this: *mut Self,
        __first: *const list_i32,
        __last: *const list_i32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_list_i32___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_list_i32___destroy_vector>(
            &raw mut guard,
            vector_list_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_f4bc(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_list_i32___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_f4bc(
        this: *mut Self,
        __first: *const list_i32,
        __last: *const list_i32,
        __n: usize,
    ) {
        let mut tx = vector_list_i32__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_1697(
            __vector_layout_list_i32_allocator_list_i32::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_vector_u8_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_vector_u8_allocator_vector_u8::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<vector_JsType>>::select_on_container_copy_construction(
                *__vector_layout_vector_u8_allocator_vector_u8::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_bc4e(
            this,
            __vector_layout_vector_u8_allocator_vector_u8::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_vector_u8_allocator_vector_u8::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn ctor_vector_Matcher_Node_ptr_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_Matcher_Node_ptr_18a0::__Cr_new_T_3ed6f(
            allocator_traits_allocator_Matcher_Node_ptr::select_on_container_copy_construction(
                *__vector_layout_Matcher_Node_ptr_18a0::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_899d(
            this,
            __vector_layout_Matcher_Node_ptr_18a0::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_Matcher_Node_ptr_18a0::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Matcher_Node_ptr_ref_4b60f(this: *mut Self, __x: *const Matcher<*mut Node>) {
        Self::emplace_back_Matcher_Node_ptr_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Matcher_Node_ptr_ref_d2a4a(this: *mut Self, __x: *mut Matcher<*mut Node>) {
        Self::emplace_back_Matcher_Node_ptr(this, __x);
    }

    #[inline]
    pub unsafe fn __init_with_size_899d(
        this: *mut Self,
        __first: *const Matcher<*mut Node>,
        __last: *const Matcher<*mut Node>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_Matcher_Node_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_Matcher_Node_ptr___destroy_vector>(
            &raw mut guard,
            vector_Matcher_Node_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_3daa(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_Matcher_Node_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3daa(
        this: *mut Self,
        __first: *const Matcher<*mut Node>,
        __last: *const Matcher<*mut Node>,
        __n: usize,
    ) {
        let mut tx = vector_Matcher_Node_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_4f41(
            __vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_Node_ptr_ref(
        this: *mut Self,
        __args: *const Matcher<*mut Node>,
    ) -> *mut Matcher<*mut Node> {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher<*mut Node>>);
        __Cr___split_buffer_03b59::<Matcher<*mut Node>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_39e2::end(v as *mut __split_buffer_size_layout_39e2);
        allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_cd36(
            *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_39e2::__set_sentinel(v as *mut __split_buffer_size_layout_39e2, end);
        __vector_layout_Matcher_Node_ptr_18a0::__relocate___split_buffer_Matcher_Node_ptr_22a5_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_Node_ptr(
        this: *mut Self,
        __args: *mut Matcher<*mut Node>,
    ) -> *mut Matcher<*mut Node> {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher<*mut Node>>);
        __Cr___split_buffer_03b59::<Matcher<*mut Node>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_39e2::end(v as *mut __split_buffer_size_layout_39e2);
        allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_2f10(
            *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_39e2::__set_sentinel(v as *mut __split_buffer_size_layout_39e2, end);
        __vector_layout_Matcher_Node_ptr_18a0::__relocate___split_buffer_Matcher_Node_ptr_22a5_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_Node_ptr_ref(
        this: *mut Self,
        __args: *const Matcher<*mut Node>,
    ) -> *mut Matcher<*mut Node> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_cd36(
                *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_Node_ptr_18a0::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_Node_ptr_18a0::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_Node_ptr_ref(this, __args);
        }
        __vector_layout_Matcher_Node_ptr_18a0::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_Node_ptr(
        this: *mut Self,
        __args: *mut Matcher<*mut Node>,
    ) -> *mut Matcher<*mut Node> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_Matcher_Node_ptr::construct_Matcher_Node_ptr_2f10(
                *__vector_layout_Matcher_Node_ptr_18a0::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_Node_ptr_18a0::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_Node_ptr_18a0::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_Node_ptr(this, __args);
        }
        __vector_layout_Matcher_Node_ptr_18a0::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_pair_string_string_8eb35(
        this: *mut Self,
        __il: initializer_list<pair_const_string_const_string>,
    ) {
        (*this).__layout_ = __vector_layout_3c0c::new();
        Self::__init_with_size_13ec(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_vector_string {
    #[inline]
    pub unsafe fn ctor_initializer_list_vector_string(this: *mut Self, __il: initializer_list<vector_string>) {
        (*this).__layout_ = __vector_layout_vector_string_789a::new();
        Self::__init_with_size_510a(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __init_with_size_510a(
        this: *mut Self,
        __first: *const vector_string,
        __last: *const vector_string,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_vector_string___destroy_vector>(
            &raw mut guard,
            vector_vector_string___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__construct_at_end_83c8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_83c8(
        this: *mut Self,
        __first: *const vector_string,
        __last: *const vector_string,
        __n: usize,
    ) {
        let mut tx = vector_vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_e004(
            __vector_layout_vector_string_789a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_SpaceStatistics {
    #[inline]
    pub unsafe fn op_assign_vector_SpaceStatistics_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_SpaceStatistics_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_6025e(this: *mut Self) {
        if !__vector_layout_SpaceStatistics_cb4d::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_ce541(this);
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_SpaceStatistics_cb4d::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SpaceStatistics_cb4d::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_SpaceStatistics_cb4d::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_SpaceStatistics_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_6025e(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_SpaceStatistics_cb4d::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_op_assign_vector_TorqueMessage_ref_b6ce2(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_vector_TorqueMessage_ref_true_type_81d51(
            this,
            __x,
            rt::zeroed!(integral_constant<bool>),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_clear_d74a8(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TorqueMessage_ptr_2da03(
            this,
            __vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TorqueMessage_ptr_2da03(this: *mut Self, __new_last: *mut TorqueMessage) {
        let mut soon_to_be_end = __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TorqueMessage>>::destroy_allocator_TorqueMessage_ref(
                *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TorqueMessage_b263::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_b2250(this: *mut Self) {
        if !__vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_d74a8(this);
            allocator_traits::<allocator<TorqueMessage>>::__Cr_deallocate_T_T_usize_3a201(
                __vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_TorqueMessage_b263::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_vector_TorqueMessage_ref_true_type_81d51(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_b2250(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_TorqueMessage_b263::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_AnyInvocable_fn {
    #[inline]
    pub unsafe fn push_back_AnyInvocable_fn_ref(this: *mut Self, __x: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>) {
        Self::emplace_back_AnyInvocable_fn(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_AnyInvocable_fn(
        this: *mut Self,
        __args: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) -> *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
        rt::local!(v, __split_buffer_AnyInvocable_fn_7b9a);
        __split_buffer_AnyInvocable_fn_7b9a::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_AnyInvocable_fn_92e9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_859b::end(v as *mut __split_buffer_size_layout_859b);
        allocator_traits::<allocator_AnyInvocable_fn>::construct_AnyInvocable_fn_a905(
            *__vector_layout_AnyInvocable_fn_92e9::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_859b::__set_sentinel(v as *mut __split_buffer_size_layout_859b, end);
        __vector_layout_AnyInvocable_fn_92e9::__relocate___split_buffer_AnyInvocable_fn_7b9a_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_AnyInvocable_fn(
        this: *mut Self,
        __args: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) -> *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_AnyInvocable_fn>::construct_AnyInvocable_fn_a905(
                *__vector_layout_AnyInvocable_fn_92e9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_AnyInvocable_fn_92e9::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_AnyInvocable_fn_92e9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_AnyInvocable_fn(this, __args);
        }
        __vector_layout_AnyInvocable_fn_92e9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_646c {
    #[inline]
    pub unsafe fn push_back_BasicMember_GCed_50b4_ref(this: *mut Self, __x: *mut BasicMember_const_GCed_a77d) {
        Self::emplace_back_c7d7(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_9469(
        this: *mut Self,
        __args: *mut BasicMember_const_GCed_a77d,
    ) -> *mut BasicMember_const_GCed_a77d {
        rt::local!(v, __Cr___split_buffer_03b59<BasicMember_const_GCed_a77d>);
        __Cr___split_buffer_03b59::<BasicMember_const_GCed_a77d>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_bbaa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0956::end(v as *mut __split_buffer_size_layout_0956);
        allocator_traits::<allocator<BasicMember_const_GCed_a77d>>::construct_e523(
            *__vector_layout_bbaa::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0956::__set_sentinel(v as *mut __split_buffer_size_layout_0956, end);
        __vector_layout_bbaa::__relocate___split_buffer_9cec_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_c7d7(
        this: *mut Self,
        __args: *mut BasicMember_const_GCed_a77d,
    ) -> *mut BasicMember_const_GCed_a77d {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BasicMember_const_GCed_a77d>>::construct_e523(
                *__vector_layout_bbaa::__alloc(&raw mut (*this).__layout_),
                __vector_layout_bbaa::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_bbaa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_9469(this, __args);
        }
        __vector_layout_bbaa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_8f3c {
    #[inline]
    pub unsafe fn push_back_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
        this: *mut Self,
        __x: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) {
        Self::emplace_back_1368(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_68b3(
        this: *mut Self,
        __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
        rt::local!(v, __Cr___split_buffer_03b59<BasicPersistent_GCed_240_StrongPersistentPolicy>);
        __Cr___split_buffer_03b59::<BasicPersistent_GCed_240_StrongPersistentPolicy>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_f97a_4f97a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_00ca::end(v as *mut __split_buffer_size_layout_00ca);
        allocator_traits::<allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>>::construct_f9de(
            *__Cr___vector_layout_f97a_4f97a::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_00ca::__set_sentinel(v as *mut __split_buffer_size_layout_00ca, end);
        __Cr___vector_layout_f97a_4f97a::__relocate___split_buffer_5875_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_1368(
        this: *mut Self,
        __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>>::construct_f9de(
                *__Cr___vector_layout_f97a_4f97a::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_f97a_4f97a::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_f97a_4f97a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_68b3(this, __args);
        }
        __Cr___vector_layout_f97a_4f97a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_i32_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_i32_ref_ref(this: *mut Self, __x: *mut Matcher_i32_ref) {
        Self::emplace_back_Matcher_i32_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_c7952(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<Matcher_i32_ref>);
            __Cr___split_buffer_03b59::<Matcher_i32_ref>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Matcher_i32_ref_97a0::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Matcher_i32_ref_97a0::__relocate___split_buffer_Matcher_i32_ref_88f7_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_i32_ref(
        this: *mut Self,
        __args: *mut Matcher_i32_ref,
    ) -> *mut Matcher_i32_ref {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher_i32_ref>);
        __Cr___split_buffer_03b59::<Matcher_i32_ref>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_i32_ref_97a0::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_18e9::end(v as *mut __split_buffer_size_layout_18e9);
        allocator_traits::<allocator<Matcher_i32_ref>>::construct_Matcher_i32_ref_953f(
            *__vector_layout_Matcher_i32_ref_97a0::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_18e9::__set_sentinel(v as *mut __split_buffer_size_layout_18e9, end);
        __vector_layout_Matcher_i32_ref_97a0::__relocate___split_buffer_Matcher_i32_ref_88f7_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_i32_ref(this: *mut Self, __args: *mut Matcher_i32_ref) -> *mut Matcher_i32_ref {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Matcher_i32_ref>>::construct_Matcher_i32_ref_953f(
                *__vector_layout_Matcher_i32_ref_97a0::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_i32_ref_97a0::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_i32_ref_97a0::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_i32_ref(this, __args);
        }
        __vector_layout_Matcher_i32_ref_97a0::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_b75c {
    #[inline]
    pub unsafe fn push_back_Matcher_f37d_ref(this: *mut Self, __x: *mut Matcher_f37d) {
        Self::emplace_back_b2d7(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3e38(this: *mut Self, __args: *mut Matcher_f37d) -> *mut Matcher_f37d {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher_f37d>);
        __Cr___split_buffer_03b59::<Matcher_f37d>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4f4e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f398::end(v as *mut __split_buffer_size_layout_f398);
        allocator_traits::<allocator<Matcher_f37d>>::construct_360c(
            *__vector_layout_4f4e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f398::__set_sentinel(v as *mut __split_buffer_size_layout_f398, end);
        __vector_layout_4f4e::__relocate___split_buffer_54dd_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_b2d7(this: *mut Self, __args: *mut Matcher_f37d) -> *mut Matcher_f37d {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Matcher_f37d>>::construct_360c(
                *__vector_layout_4f4e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4f4e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_4f4e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_3e38(this, __args);
        }
        __vector_layout_4f4e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_u8_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_u8_ref_ref(this: *mut Self, __x: *mut Matcher<*const u8, u8>) {
        Self::emplace_back_Matcher_u8_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_ee64c(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_Matcher_u8_ref_4f84);
            __split_buffer_Matcher_u8_ref_4f84::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Matcher_u8_ref_6220::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Matcher_u8_ref_6220::__relocate___split_buffer_Matcher_u8_ref_4f84_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_u8_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u8, u8>,
    ) -> *mut Matcher<*const u8, u8> {
        rt::local!(v, __split_buffer_Matcher_u8_ref_4f84);
        __split_buffer_Matcher_u8_ref_4f84::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_u8_ref_6220::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3f8c::end(v as *mut __split_buffer_size_layout_3f8c);
        allocator_traits::<allocator_Matcher_u8_ref>::construct_Matcher_u8_ref_Matcher_u8_ref_0(
            *__vector_layout_Matcher_u8_ref_6220::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3f8c::__set_sentinel(v as *mut __split_buffer_size_layout_3f8c, end);
        __vector_layout_Matcher_u8_ref_6220::__relocate___split_buffer_Matcher_u8_ref_4f84_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_u8_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u8, u8>,
    ) -> *mut Matcher<*const u8, u8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Matcher_u8_ref>::construct_Matcher_u8_ref_Matcher_u8_ref_0(
                *__vector_layout_Matcher_u8_ref_6220::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_u8_ref_6220::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_u8_ref_6220::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_u8_ref(this, __args);
        }
        __vector_layout_Matcher_u8_ref_6220::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_u32_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_u32_ref_ref(this: *mut Self, __x: *mut Matcher<*const u32, u32>) {
        Self::emplace_back_Matcher_u32_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_6c021(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_Matcher_u32_ref_1a64);
            __split_buffer_Matcher_u32_ref_1a64::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Matcher_u32_ref_c0bf::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Matcher_u32_ref_c0bf::__relocate___split_buffer_Matcher_u32_ref_1a64_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_u32_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u32, u32>,
    ) -> *mut Matcher<*const u32, u32> {
        rt::local!(v, __split_buffer_Matcher_u32_ref_1a64);
        __split_buffer_Matcher_u32_ref_1a64::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_u32_ref_c0bf::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d05d::end(v as *mut __split_buffer_size_layout_d05d);
        allocator_traits::<allocator_Matcher_u32_ref>::construct_Matcher_u32_ref_f60e(
            *__vector_layout_Matcher_u32_ref_c0bf::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d05d::__set_sentinel(v as *mut __split_buffer_size_layout_d05d, end);
        __vector_layout_Matcher_u32_ref_c0bf::__relocate___split_buffer_Matcher_u32_ref_1a64_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_u32_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u32, u32>,
    ) -> *mut Matcher<*const u32, u32> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Matcher_u32_ref>::construct_Matcher_u32_ref_f60e(
                *__vector_layout_Matcher_u32_ref_c0bf::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_u32_ref_c0bf::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_u32_ref_c0bf::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_u32_ref(this, __args);
        }
        __vector_layout_Matcher_u32_ref_c0bf::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_u16_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_u16_ref_ref(this: *mut Self, __x: *mut Matcher<*const u16, u16>) {
        Self::emplace_back_Matcher_u16_ref(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_u16_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u16, u16>,
    ) -> *mut Matcher<*const u16, u16> {
        rt::local!(v, __split_buffer_Matcher_u16_ref_0fb9);
        __split_buffer_Matcher_u16_ref_0fb9::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Matcher_u16_ref_18e0::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4445::end(v as *mut __split_buffer_size_layout_4445);
        allocator_traits::<allocator_Matcher_u16_ref>::construct_Matcher_u16_ref_afae(
            *__vector_layout_Matcher_u16_ref_18e0::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4445::__set_sentinel(v as *mut __split_buffer_size_layout_4445, end);
        __vector_layout_Matcher_u16_ref_18e0::__relocate___split_buffer_Matcher_u16_ref_0fb9_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_u16_ref(
        this: *mut Self,
        __args: *mut Matcher<*const u16, u16>,
    ) -> *mut Matcher<*const u16, u16> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Matcher_u16_ref>::construct_Matcher_u16_ref_afae(
                *__vector_layout_Matcher_u16_ref_18e0::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Matcher_u16_ref_18e0::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Matcher_u16_ref_18e0::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_u16_ref(this, __args);
        }
        __vector_layout_Matcher_u16_ref_18e0::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_TryAbortResult_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_TryAbortResult_ref_ref(this: *mut Self, __x: *mut Matcher_TryAbortResult_ref) {
        Self::emplace_back_Matcher_TryAbortResult_ref(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_TryAbortResult_ref(
        this: *mut Self,
        __args: *mut Matcher_TryAbortResult_ref,
    ) -> *mut Matcher_TryAbortResult_ref {
        rt::local!(v, __Cr___split_buffer_03b59<Matcher_TryAbortResult_ref>);
        __Cr___split_buffer_03b59::<Matcher_TryAbortResult_ref>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f46c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ebae::end(v as *mut __split_buffer_size_layout_ebae);
        allocator_traits::<allocator<Matcher_TryAbortResult_ref>>::construct_12a5(
            *__vector_layout_f46c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ebae::__set_sentinel(v as *mut __split_buffer_size_layout_ebae, end);
        __vector_layout_f46c::__relocate___split_buffer_4374_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_TryAbortResult_ref(
        this: *mut Self,
        __args: *mut Matcher_TryAbortResult_ref,
    ) -> *mut Matcher_TryAbortResult_ref {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Matcher_TryAbortResult_ref>>::construct_12a5(
                *__vector_layout_f46c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f46c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f46c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_TryAbortResult_ref(this, __args);
        }
        __vector_layout_f46c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_BasicBlock_ptr_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_BasicBlock_ptr_ref_ref(
        this: *mut Self,
        __x: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    ) {
        Self::emplace_back_Matcher_BasicBlock_ptr_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_7beea(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_fe6c);
            __split_buffer_fe6c::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_b1be::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_b1be::__relocate___split_buffer_fe6c_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_BasicBlock_ptr_ref(
        this: *mut Self,
        __args: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    ) -> *mut Matcher<*const *mut BasicBlock, *mut BasicBlock> {
        rt::local!(v, __split_buffer_fe6c);
        __split_buffer_fe6c::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b1be::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ae08::end(v as *mut __split_buffer_size_layout_ae08);
        allocator_traits::<allocator_Matcher_BasicBlock_ptr_ref>::construct_0774(
            *__vector_layout_b1be::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ae08::__set_sentinel(v as *mut __split_buffer_size_layout_ae08, end);
        __vector_layout_b1be::__relocate___split_buffer_fe6c_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_BasicBlock_ptr_ref(
        this: *mut Self,
        __args: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    ) -> *mut Matcher<*const *mut BasicBlock, *mut BasicBlock> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Matcher_BasicBlock_ptr_ref>::construct_0774(
                *__vector_layout_b1be::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b1be::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_b1be::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_BasicBlock_ptr_ref(this, __args);
        }
        __vector_layout_b1be::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn push_back_Matcher_Node_ptr_ref_ref(this: *mut Self, __x: *mut Matcher<*const *mut Node, *mut Node>) {
        Self::emplace_back_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_c45b5(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_b19e);
            __split_buffer_b19e::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_fa22::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_fa22::__relocate___split_buffer_b19e_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_ref(
        this: *mut Self,
        __args: *mut Matcher<*const *mut Node, *mut Node>,
    ) -> *mut Matcher<*const *mut Node, *mut Node> {
        rt::local!(v, __split_buffer_b19e);
        __split_buffer_b19e::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fa22::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_64df::end(v as *mut __split_buffer_size_layout_64df);
        allocator_traits::<allocator_Matcher_Node_ptr_ref>::construct_bf79(
            *__vector_layout_fa22::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_64df::__set_sentinel(v as *mut __split_buffer_size_layout_64df, end);
        __vector_layout_fa22::__relocate___split_buffer_b19e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_ref(
        this: *mut Self,
        __args: *mut Matcher<*const *mut Node, *mut Node>,
    ) -> *mut Matcher<*const *mut Node, *mut Node> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_Matcher_Node_ptr_ref>::construct_bf79(
                *__vector_layout_fa22::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fa22::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_fa22::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Matcher_Node_ptr_ref_Matcher_Node_ptr_ref_ref(this, __args);
        }
        __vector_layout_fa22::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_FieldType {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_FieldType_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __x: *mut FieldType,
    ) -> __wrap_iter<*mut FieldType> {
        Self::emplace_FieldType(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_3083(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
    ) -> __wrap_iter<*mut FieldType> {
        Self::__insert_with_size_f96a(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<FieldType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_d956(
        this: *mut Self,
        __first: __wrap_iter<*const FieldType>,
        __n: isize,
        __position: *mut FieldType,
    ) {
        __copy_n_def5(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_7b3c(
        this: *mut Self,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
        __n: usize,
    ) {
        let mut tx = vector_FieldType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_25b8(
            *__vector_layout_FieldType_allocator_FieldType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn emplace_FieldType(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __args: *mut FieldType,
    ) -> __wrap_iter<*mut FieldType> {
        let mut p = __vector_layout_FieldType_allocator_FieldType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<FieldType>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_FieldType_allocator_FieldType::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_cd45f(this, __args);
            } else {
                rt::local!(tmp, __temp_value<FieldType>);
                __temp_value::<FieldType>::__Cr_ctor_T_T_47_c7ae1(
                    tmp,
                    __vector_layout_FieldType_allocator_FieldType::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                Self::__Cr___move_range_T_T_T_7e4a7::<29>(this, p, end, p.add(1));
                FieldType::op_assign(p, __temp_value::<FieldType>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<FieldType>);
            __Cr___split_buffer_03b59::<FieldType>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_FieldType_allocator_FieldType::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_FieldType_allocator_FieldType::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<FieldType>::__Cr_emplace_back_T_943_f74d5::<29>(v, __args);
            p = __vector_layout_FieldType_allocator_FieldType::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<FieldType>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_f96a(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
        __n: isize,
    ) -> __wrap_iter<*mut FieldType> {
        let mut p = __vector_layout_FieldType_allocator_FieldType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<FieldType>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_FieldType_allocator_FieldType::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __vector_layout_FieldType_allocator_FieldType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<FieldType>(__first, dx);
                    Self::__construct_at_end_7b3c(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_7e4a7::<29>(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_d956(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_7e4a7::<29>(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_d956(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<FieldType>);
                __Cr___split_buffer_03b59::<FieldType>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __vector_layout_FieldType_allocator_FieldType::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__vector_layout_FieldType_allocator_FieldType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<FieldType>::__Cr___construct_at_end_with_size_T_usize_796_a380b(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_FieldType_allocator_FieldType::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<FieldType>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_ValType {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_ValType_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __x: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        Self::emplace_ValType(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_ValType_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __first: __wrap_iter<*const ValType>,
        __last: __wrap_iter<*const ValType>,
    ) -> __wrap_iter<*mut ValType> {
        Self::__insert_with_size_edeb(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<ValType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn emplace_ValType(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __args: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        let mut p = __vector_layout_ValType_allocator_ValType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<ValType>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_ValType_allocator_ValType::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_cd45f(this, __args);
            } else {
                rt::local!(tmp, __temp_value<ValType>);
                __temp_value::<ValType>::__Cr_ctor_T_T_47_c7ae1(
                    tmp,
                    __vector_layout_ValType_allocator_ValType::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                Self::__Cr___move_range_T_T_T_8ed7b(this, p, end, p.add(1));
                *p = *__temp_value::<ValType>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<ValType>);
            __Cr___split_buffer_03b59::<ValType>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_ValType_allocator_ValType::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_ValType_allocator_ValType::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<ValType>::emplace_back_ValType(v, __args);
            p = __vector_layout_ValType_allocator_ValType::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<ValType>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_edeb(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __first: __wrap_iter<*const ValType>,
        __last: __wrap_iter<*const ValType>,
        __n: isize,
    ) -> __wrap_iter<*mut ValType> {
        let mut p = __vector_layout_ValType_allocator_ValType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<ValType>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_ValType_allocator_ValType::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __vector_layout_ValType_allocator_ValType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<ValType>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_fdf25(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_8ed7b(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_05a45(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_8ed7b(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_05a45(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<ValType>);
                __Cr___split_buffer_03b59::<ValType>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_ValType_allocator_ValType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_ValType_allocator_ValType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<ValType>::__Cr___construct_at_end_with_size_T_usize_796_a380b(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_ValType_allocator_ValType::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<ValType>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_string_view {
    #[inline]
    pub unsafe fn insert___wrap_iter_raw_view_ptr_0(
        this: *mut Self,
        __position: __wrap_iter_const_string_view_ptr,
        __first: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __last: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
    ) -> __wrap_iter_string_view_ptr {
        Self::__insert_with_size_5c19(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<
                Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
            >(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_d3aa(
        this: *mut Self,
        mut __first: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __n: isize,
        mut __position: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(tmp, __temp_value_string_view_45dd);
                __temp_value_string_view_45dd::ctor_raw_view_ref(
                    tmp,
                    __vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
                    *__first.op_deref(),
                );
                *__position = *__temp_value_string_view_45dd::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_2555(
        this: *mut Self,
        __first: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __last: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __n: usize,
    ) {
        let mut tx = vector_string_view__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6166(
            __vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_5c19(
        this: *mut Self,
        __position: __wrap_iter_const_string_view_ptr,
        __first: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __last: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __n: isize,
    ) -> __wrap_iter_string_view_ptr {
        let mut p = __vector_layout_string_view_eb05::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<basic_string_view<i8, char_traits_i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_string_view_eb05::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end = __vector_layout_string_view_eb05::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view>(__first, dx);
                    Self::__construct_at_end_2555(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_d3aa(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_d3aa(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer_string_view_d355);
                __split_buffer_string_view_d355::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_string_view_eb05::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_string_view_eb05::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __split_buffer_string_view_d355::__construct_at_end_with_size___wrap_iter_raw_view_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_string_view_eb05::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __split_buffer_string_view_d355,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector_GenerationLimit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_GenerationLimit__ConstructTransaction) {
        vector_GenerationLimit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Value__ConstructTransaction_84279 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Value__ConstructTransaction_84279) {
        __Cr_vector_Value__ConstructTransaction_84279::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LastEdgeAndCounter__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LastEdgeAndCounter__ConstructTransaction) {
        vector_LastEdgeAndCounter__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_OldLimit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_OldLimit__ConstructTransaction) {
        vector_OldLimit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_TestCase__ConstructTransaction_bc7a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase__ConstructTransaction_bc7a2) {
        __Cr_vector_TestCase__ConstructTransaction_bc7a2::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_TestCase__ConstructTransaction_14ec2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase__ConstructTransaction_14ec2) {
        __Cr_vector_TestCase__ConstructTransaction_14ec2::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_TestCase__ConstructTransaction_eef75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase__ConstructTransaction_eef75) {
        __Cr_vector_TestCase__ConstructTransaction_eef75::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_TestCase__ConstructTransaction_9ce65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_TestCase__ConstructTransaction_9ce65) {
        __Cr_vector_TestCase__ConstructTransaction_9ce65::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Wrapped_574a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Wrapped_574a__ConstructTransaction) {
        vector_Wrapped_574a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_YoungLimit__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_YoungLimit__ConstructTransaction) {
        vector_YoungLimit__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_i8_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i8_ptr__ConstructTransaction) {
        vector_i8_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CustomSpaceIndex__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CustomSpaceIndex__ConstructTransaction) {
        vector_CustomSpaceIndex__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_2e1d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2e1d__ConstructTransaction) {
        vector_2e1d__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_9c23__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_9c23__ConstructTransaction) {
        vector_9c23__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_f5f1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f5f1__ConstructTransaction) {
        vector_f5f1__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_00e3__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_00e3__ConstructTransaction) {
        vector_00e3__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_f70f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f70f__ConstructTransaction) {
        vector_f70f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_f974__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_f974__ConstructTransaction) {
        vector_f974__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CopyableAny__ConstructTransaction) {
        vector_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_string__ConstructTransaction) {
        vector_DictionaryEntry_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_vector_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_i32__ConstructTransaction) {
        vector_DictionaryEntry_vector_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_vector_u8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_u8__ConstructTransaction) {
        vector_DictionaryEntry_vector_u8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DictionaryEntry_vector_u16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DictionaryEntry_vector_u16__ConstructTransaction) {
        vector_DictionaryEntry_vector_u16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Edge__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Edge__ConstructTransaction) {
        vector_Edge__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_State__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_State__ConstructTransaction) {
        vector_State__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_StateTransition__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StateTransition__ConstructTransaction) {
        vector_StateTransition__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ASTNode__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ASTNode__ConstructTransaction) {
        vector_ASTNode__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_IRObject__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_IRObject__ConstructTransaction) {
        vector_IRObject__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_i32_RecyclingZoneAllocator_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32_RecyclingZoneAllocator_i32__ConstructTransaction) {
        vector_i32_RecyclingZoneAllocator_i32__ConstructTransaction::__Cr_dtor_839f7(this)
    }
}

impl rt::Destroy for vector_i32_ZoneIntAllocator__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_i32_ZoneIntAllocator__ConstructTransaction) {
        vector_i32_ZoneIntAllocator__ConstructTransaction::__Cr_dtor_839f7(this)
    }
}

impl rt::Destroy for vector_Prefilter_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Prefilter_ptr__ConstructTransaction) {
        vector_Prefilter_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Entry__ConstructTransaction_116a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry__ConstructTransaction_116a2) {
        __Cr_vector_Entry__ConstructTransaction_116a2::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Regexp_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Regexp_ptr__ConstructTransaction) {
        vector_Regexp_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_f64_8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f64_8__ConstructTransaction) {
        vector_array_f64_8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_f32_16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f32_16__ConstructTransaction) {
        vector_array_f32_16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_f32_8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_f32_8__ConstructTransaction) {
        vector_array_f32_8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_i32_4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i32_4__ConstructTransaction) {
        vector_array_i32_4__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_i16_16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i16_16__ConstructTransaction) {
        vector_array_i16_16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_i8_32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_i8_32__ConstructTransaction) {
        vector_array_i8_32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_u8_16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u8_16__ConstructTransaction) {
        vector_array_u8_16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_u8_32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u8_32__ConstructTransaction) {
        vector_array_u8_32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_usize_12__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_12__ConstructTransaction) {
        vector_array_usize_12__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_usize_4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_4__ConstructTransaction) {
        vector_array_usize_4__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_usize_8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_usize_8__ConstructTransaction) {
        vector_array_usize_8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_array_u16_16__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_array_u16_16__ConstructTransaction) {
        vector_array_u16_16__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_list_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_list_CopyableAny__ConstructTransaction) {
        vector_list_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_list_ElementOfImplCorpusType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_list_ElementOfImplCorpusType__ConstructTransaction) {
        vector_list_ElementOfImplCorpusType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_list_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_list_i32__ConstructTransaction) {
        vector_list_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_list_tuple_i8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_list_tuple_i8__ConstructTransaction) {
        vector_list_tuple_i8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_a928__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a928__ConstructTransaction) {
        vector_a928__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ff05__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ff05__ConstructTransaction) {
        vector_ff05__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e717__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e717__ConstructTransaction) {
        vector_e717__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_list_tuple_string_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_list_tuple_string_CopyableAny__ConstructTransaction) {
        vector_list_tuple_string_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_479f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_479f__ConstructTransaction) {
        vector_479f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_7d62__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7d62__ConstructTransaction) {
        vector_7d62__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_957a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_957a__ConstructTransaction) {
        vector_957a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_4e46__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4e46__ConstructTransaction) {
        vector_4e46__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e374__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e374__ConstructTransaction) {
        vector_e374__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_358e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_358e__ConstructTransaction) {
        vector_358e__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_map_i32_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_map_i32_i32__ConstructTransaction) {
        vector_map_i32_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_optional_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_optional_i32__ConstructTransaction) {
        vector_optional_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_const_i8_ptr_const_i8_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_i8_ptr_const_i8_ptr__ConstructTransaction) {
        vector_pair_const_i8_ptr_const_i8_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_f64_usize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_f64_usize__ConstructTransaction) {
        vector_pair_f64_usize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_string_usize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_usize__ConstructTransaction) {
        vector_pair_string_usize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_string_ByteSize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_ByteSize__ConstructTransaction) {
        vector_pair_string_ByteSize__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_vector_i32_vector_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_vector_i32_vector_i32__ConstructTransaction) {
        vector_pair_vector_i32_vector_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_542c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_542c__ConstructTransaction) {
        vector_542c__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_bool__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_bool__ConstructTransaction) {
        vector_tuple_bool__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_i8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i8__ConstructTransaction) {
        vector_tuple_i8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_const_i8_ptr_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_const_i8_ptr_i32__ConstructTransaction) {
        vector_tuple_const_i8_ptr_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_f64__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_f64__ConstructTransaction) {
        vector_tuple_f64__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_164e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_164e__ConstructTransaction) {
        vector_164e__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_9bb9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_9bb9__ConstructTransaction) {
        vector_9bb9__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_CopyableAny_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_CopyableAny_CopyableAny__ConstructTransaction) {
        vector_tuple_CopyableAny_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_CopyableAny__ConstructTransaction) {
        vector_tuple_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_70a6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_70a6__ConstructTransaction) {
        vector_70a6__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_8c51__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8c51__ConstructTransaction) {
        vector_8c51__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_a206__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a206__ConstructTransaction) {
        vector_a206__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_59b6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_59b6__ConstructTransaction) {
        vector_59b6__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_7325__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7325__ConstructTransaction) {
        vector_7325__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ef39__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ef39__ConstructTransaction) {
        vector_ef39__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e5dc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e5dc__ConstructTransaction) {
        vector_e5dc__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_3270__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_3270__ConstructTransaction) {
        vector_3270__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ef34__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ef34__ConstructTransaction) {
        vector_ef34__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_ElementOfImplCorpusType_u8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_ElementOfImplCorpusType_u8__ConstructTransaction) {
        vector_tuple_ElementOfImplCorpusType_u8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_ElementOfImplCorpusType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_ElementOfImplCorpusType__ConstructTransaction) {
        vector_tuple_ElementOfImplCorpusType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_7d3a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7d3a__ConstructTransaction) {
        vector_7d3a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_i32_i32_tuple_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32_i32_tuple_i32__ConstructTransaction) {
        vector_tuple_i32_i32_tuple_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction) {
        vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_i32_i32_vector_u8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32_i32_vector_u8__ConstructTransaction) {
        vector_tuple_i32_i32_vector_u8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_i32__ConstructTransaction) {
        vector_tuple_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_array_i32_4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_array_i32_4__ConstructTransaction) {
        vector_tuple_array_i32_4__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_list_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_list_CopyableAny__ConstructTransaction) {
        vector_tuple_list_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_list_i32_list_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_list_i32_list_i32__ConstructTransaction) {
        vector_tuple_list_i32_list_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_c082__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c082__ConstructTransaction) {
        vector_c082__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e2f6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e2f6__ConstructTransaction) {
        vector_e2f6__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_fd53__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_fd53__ConstructTransaction) {
        vector_fd53__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_5554__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_5554__ConstructTransaction) {
        vector_5554__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_82ca__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_82ca__ConstructTransaction) {
        vector_82ca__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_9887__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_9887__ConstructTransaction) {
        vector_9887__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_891e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_891e__ConstructTransaction) {
        vector_891e__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_string_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string_CopyableAny__ConstructTransaction) {
        vector_tuple_string_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_string_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string_string__ConstructTransaction) {
        vector_tuple_string_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_string__ConstructTransaction) {
        vector_tuple_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_0e9d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_0e9d__ConstructTransaction) {
        vector_0e9d__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_tuple_CopyableAny__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_tuple_CopyableAny__ConstructTransaction) {
        vector_tuple_tuple_CopyableAny__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_304f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_304f__ConstructTransaction) {
        vector_304f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_0429__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_0429__ConstructTransaction) {
        vector_0429__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_e52f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e52f__ConstructTransaction) {
        vector_e52f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_7609__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7609__ConstructTransaction) {
        vector_7609__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_934a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_934a__ConstructTransaction) {
        vector_934a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_2619__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2619__ConstructTransaction) {
        vector_2619__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_b57b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_b57b__ConstructTransaction) {
        vector_b57b__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_d124__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_d124__ConstructTransaction) {
        vector_d124__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_variant_Flag_Flag__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_variant_Flag_Flag__ConstructTransaction) {
        vector_tuple_variant_Flag_Flag__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_vector_i32_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_vector_i32_i32__ConstructTransaction) {
        vector_tuple_vector_i32_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_u8_ElementOfImplCorpusType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_u8_ElementOfImplCorpusType__ConstructTransaction) {
        vector_tuple_u8_ElementOfImplCorpusType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_tuple_u32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_tuple_u32__ConstructTransaction) {
        vector_tuple_u32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_unique_ptr_MutexTestThread__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_MutexTestThread__ConstructTransaction) {
        vector_unique_ptr_MutexTestThread__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_8556__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_8556__ConstructTransaction) {
        vector_8556__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_a57f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a57f__ConstructTransaction) {
        vector_a57f__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_27c8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_27c8__ConstructTransaction) {
        vector_27c8__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_536b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_536b__ConstructTransaction) {
        vector_536b__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_7d2a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_7d2a__ConstructTransaction) {
        vector_7d2a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_0d6f__ConstructTransaction {
    pub __v_: *mut vector_0d6f,
    pub __pos_: *mut variant_d3fa,
    pub __new_end_: *const variant_d3fa,
}

impl rt::Destroy for vector_0d6f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_0d6f__ConstructTransaction) { vector_0d6f__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_1f82__ConstructTransaction {
    pub __v_: *mut vector_1f82,
    pub __pos_: *mut variant_e1d0,
    pub __new_end_: *const variant_e1d0,
}

impl rt::Destroy for vector_1f82__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_1f82__ConstructTransaction) { vector_1f82__ConstructTransaction::dtor(this) }
}

impl rt::Destroy for vector_165a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_165a__ConstructTransaction) {
        vector_165a__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_a654__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a654__ConstructTransaction) {
        vector_a654__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_743c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_743c__ConstructTransaction) {
        vector_743c__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_a416__ConstructTransaction {
    pub __v_: *mut vector_a416,
    pub __pos_: *mut variant_37e9,
    pub __new_end_: *const variant_37e9,
}

impl rt::Destroy for vector_a416__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_a416__ConstructTransaction) { vector_a416__ConstructTransaction::dtor(this) }
}

impl rt::Destroy for vector_e284__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_e284__ConstructTransaction) {
        vector_e284__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_variant_Flag_Flag__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_Flag_Flag__ConstructTransaction) {
        vector_variant_Flag_Flag__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_LastEdgeAndCounter__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_LastEdgeAndCounter__ConstructTransaction) {
        vector_vector_LastEdgeAndCounter__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_bool__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_bool__ConstructTransaction) {
        vector_vector_bool__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_Edge__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Edge__ConstructTransaction) {
        vector_vector_Edge__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_i32__ConstructTransaction) {
        vector_vector_i32__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_vector_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_string__ConstructTransaction) {
        vector_vector_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Matcher_Node_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Matcher_Node_ptr__ConstructTransaction) {
        vector_Matcher_Node_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_usize_StrongRootAllocator_usize__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_usize_StrongRootAllocator_usize__ConstructTransaction) {
        vector_usize_StrongRootAllocator_usize__ConstructTransaction::__Cr_dtor_839f7(this)
    }
}

impl rt::Destroy for vector_DriverActionSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DriverActionSpec__ConstructTransaction) {
        vector_DriverActionSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_EdgeSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EdgeSpec__ConstructTransaction) {
        vector_EdgeSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SourceModuleSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourceModuleSpec__ConstructTransaction) {
        vector_SourceModuleSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_StmtSpec__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StmtSpec__ConstructTransaction) {
        vector_StmtSpec__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Global_Function__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Function__ConstructTransaction) {
        vector_Global_Function__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Local_String___ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Local_String___ConstructTransaction) {
        vector_Local_String___ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MemoryRange__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MemoryRange__ConstructTransaction) {
        vector_MemoryRange__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Chunk__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Chunk__ConstructTransaction) {
        vector_Chunk__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TracedReference_Object__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TracedReference_Object__ConstructTransaction) {
        vector_TracedReference_Object__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SharedFlag__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedFlag__ConstructTransaction) {
        vector_SharedFlag__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ThreadId__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ThreadId__ConstructTransaction) {
        vector_ThreadId__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TestClass1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestClass1__ConstructTransaction) {
        vector_TestClass1__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ObjectRequest__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ObjectRequest__ConstructTransaction) {
        vector_ObjectRequest__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SnapshotScopeId__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SnapshotScopeId__ConstructTransaction) {
        vector_SnapshotScopeId__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DirectHandleUnchecked_String___ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DirectHandleUnchecked_String___ConstructTransaction) {
        vector_DirectHandleUnchecked_String___ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FlagAndName__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FlagAndName__ConstructTransaction) {
        vector_FlagAndName__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Handle_FixedArray__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_FixedArray__ConstructTransaction) {
        vector_Handle_FixedArray__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Handle_JSArray__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Handle_JSArray__ConstructTransaction) {
        vector_Handle_JSArray__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_HeapEntry_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_HeapEntry_ptr__ConstructTransaction) {
        vector_HeapEntry_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LocalUnchecked_FixedArray__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LocalUnchecked_FixedArray__ConstructTransaction) {
        vector_LocalUnchecked_FixedArray__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MachineType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MachineType__ConstructTransaction) {
        vector_MachineType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MicrotaskQueueTestConfig__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MicrotaskQueueTestConfig__ConstructTransaction) {
        vector_MicrotaskQueueTestConfig__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_NumberFormatSpan__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NumberFormatSpan__ConstructTransaction) {
        vector_NumberFormatSpan__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PositionTableEntry__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PositionTableEntry__ConstructTransaction) {
        vector_PositionTableEntry__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PropertyDetails__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PropertyDetails__ConstructTransaction) {
        vector_PropertyDetails__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Tagged_Object__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Tagged_Object__ConstructTransaction) {
        vector_Tagged_Object__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_AllocatedOperand__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AllocatedOperand__ConstructTransaction) {
        vector_AllocatedOperand__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ConstantOperand__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ConstantOperand__ConstructTransaction) {
        vector_ConstantOperand__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ElementAccess__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ElementAccess__ConstructTransaction) {
        vector_ElementAccess__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_InstructionOperand__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_InstructionOperand__ConstructTransaction) {
        vector_InstructionOperand__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_SharedOperator__ConstructTransaction_add11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_SharedOperator__ConstructTransaction_add11) {
        __Cr_vector_SharedOperator__ConstructTransaction_add11::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_SharedOperator__ConstructTransaction_5dced {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_SharedOperator__ConstructTransaction_5dced) {
        __Cr_vector_SharedOperator__ConstructTransaction_5dced::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_PureOperator__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PureOperator__ConstructTransaction) {
        vector_PureOperator__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BinaryOperation__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BinaryOperation__ConstructTransaction) {
        vector_BinaryOperation__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_LoadWithToInt64Extension__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LoadWithToInt64Extension__ConstructTransaction) {
        vector_LoadWithToInt64Extension__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MachInst2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MachInst2__ConstructTransaction) {
        vector_MachInst2__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_MemoryAccess__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MemoryAccess__ConstructTransaction) {
        vector_MemoryAccess__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_AddOrSub128__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_AddOrSub128__ConstructTransaction) {
        vector_AddOrSub128__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ArchShuffle__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ArchShuffle__ConstructTransaction) {
        vector_ArchShuffle__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BoundedLoop__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BoundedLoop__ConstructTransaction) {
        vector_BoundedLoop__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BoundedPartialLoop__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BoundedPartialLoop__ConstructTransaction) {
        vector_BoundedPartialLoop__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Float32Type__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Float32Type__ConstructTransaction) {
        vector_Float32Type__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Float64Type__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Float64Type__ConstructTransaction) {
        vector_Float64Type__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_OverflowBinopOp__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_OverflowBinopOp__ConstructTransaction) {
        vector_OverflowBinopOp__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ShuffleWithZeroInput__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ShuffleWithZeroInput__ConstructTransaction) {
        vector_ShuffleWithZeroInput__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SwizzleConstants__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SwizzleConstants__ConstructTransaction) {
        vector_SwizzleConstants__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Word32Type__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Word32Type__ConstructTransaction) {
        vector_Word32Type__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Word64Type__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Word64Type__ConstructTransaction) {
        vector_Word64Type__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TestCaseData__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestCaseData__ConstructTransaction) {
        vector_TestCaseData__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Node_ptr__ConstructTransaction_ad1d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr__ConstructTransaction_ad1d1) {
        __Cr_vector_Node_ptr__ConstructTransaction_ad1d1::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BreakPoint__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BreakPoint__ConstructTransaction) {
        vector_BreakPoint__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_BreakpointValues__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BreakpointValues__ConstructTransaction) {
        vector_BreakpointValues__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DebugSideTableEntry__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DebugSideTableEntry__ConstructTransaction) {
        vector_DebugSideTableEntry__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FuzzBinopOp__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FuzzBinopOp__ConstructTransaction) {
        vector_FuzzBinopOp__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FuzzExtMulPairwiseTree__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FuzzExtMulPairwiseTree__ConstructTransaction) {
        vector_FuzzExtMulPairwiseTree__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Nullability__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Nullability__ConstructTransaction) {
        vector_Nullability__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmCodeRange__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmCodeRange__ConstructTransaction) {
        vector_WasmCodeRange__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_WasmValue__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_WasmValue__ConstructTransaction) {
        vector_WasmValue__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_FieldType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_FieldType__ConstructTransaction) {
        vector_FieldType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Module__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Module__ConstructTransaction) {
        vector_Module__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_RecursionGroup__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RecursionGroup__ConstructTransaction) {
        vector_RecursionGroup__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SubType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SubType__ConstructTransaction) {
        vector_SubType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ValType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ValType__ConstructTransaction) {
        vector_ValType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_0d6f__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_0d6f, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_9015::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<variant_d3fa>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_9015::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
    }
}

impl vector_1f82__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_1f82, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_0cd9::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<variant_e1d0>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_0cd9::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
    }
}

impl vector_a416__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_a416, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_35c1::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<variant_37e9>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_35c1::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
    }
}

impl vector_PositionTableEntry {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_bface(this: *mut Self, __n: usize) {
        let mut tx = vector_PositionTableEntry__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const PositionTableEntry != new_end {
            allocator_traits::<allocator<PositionTableEntry>>::construct_PositionTableEntry_0(
                *__vector_layout_0998::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_76346(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_bface(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<PositionTableEntry>);
                __Cr___split_buffer_03b59::<PositionTableEntry>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_0998::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<PositionTableEntry>::__Cr___construct_at_end_usize_ab704(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_0998::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<PositionTableEntry>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_0998::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_c9e5 {
    #[inline]
    pub unsafe fn __Cr_reserve_usize_8f9d8(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_5b4d);
            __split_buffer_5b4d::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__vector_layout_4efa::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_4efa::__relocate___split_buffer_5b4d_ref(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_EphemeronKey_ptr_ref(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        rt::local!(v, __split_buffer_5b4d);
        __split_buffer_5b4d::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4efa::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_358c::end(v as *mut __split_buffer_size_layout_358c);
        allocator_traits::<allocator_77ff>::construct_b804(
            *__vector_layout_4efa::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_358c::__set_sentinel(v as *mut __split_buffer_size_layout_358c, end);
        __vector_layout_4efa::__relocate___split_buffer_5b4d_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_EphemeronKey_ptr_ref(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_77ff>::construct_b804(
                *__vector_layout_4efa::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4efa::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_4efa::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_EphemeronKey_ptr_ref(this, __args);
        }
        __vector_layout_4efa::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Inst {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_6248a(this: *mut Self) -> *mut Prog_Inst {
        rt::local!(v, __Cr___split_buffer_03b59<Prog_Inst>);
        __Cr___split_buffer_03b59::<Prog_Inst>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Inst_allocator_Inst::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3581::end(v as *mut __split_buffer_size_layout_3581);
        allocator_traits::<allocator<Prog_Inst>>::__Cr_construct_T_T_361_564e9::<Prog_Inst>(
            *__vector_layout_Inst_allocator_Inst::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_3581::__set_sentinel(v as *mut __split_buffer_size_layout_3581, end);
        __vector_layout_Inst_allocator_Inst::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Prog_Inst>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_21f75(this: *mut Self) -> *mut Prog_Inst {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Prog_Inst>>::__Cr_construct_T_T_361_564e9::<Prog_Inst>(
                *__vector_layout_Inst_allocator_Inst::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Inst_allocator_Inst::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_Inst_allocator_Inst::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_6248a(this);
        }
        __vector_layout_Inst_allocator_Inst::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Splice {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Regexp_ptr_ref_3327(
        this: *mut Self,
        __args: *mut Regexp,
        __args_2: *mut *mut Regexp,
        __args_3: i32,
    ) -> *mut Splice {
        rt::local!(v, __Cr___split_buffer_03b59<Splice>);
        __Cr___split_buffer_03b59::<Splice>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Splice_allocator_Splice::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e0d3::end(v as *mut __split_buffer_size_layout_e0d3);
        allocator_traits::<allocator<Splice>>::construct_Splice_7533(
            *__vector_layout_Splice_allocator_Splice::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_e0d3::__set_sentinel(v as *mut __split_buffer_size_layout_e0d3, end);
        __vector_layout_Splice_allocator_Splice::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Splice>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Regexp_ptr_ref_f786(
        this: *mut Self,
        __args: *mut Regexp,
        __args_2: *mut *mut Regexp,
        __args_3: i32,
    ) -> *mut Splice {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Splice>>::construct_Splice_7533(
                *__vector_layout_Splice_allocator_Splice::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Splice_allocator_Splice::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_Splice_allocator_Splice::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Regexp_ptr_ref_3327(this, __args, __args_2, __args_3);
        }
        __vector_layout_Splice_allocator_Splice::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_f64_usize {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_f64_i32(
        this: *mut Self,
        __args: f64,
        __args_2: i32,
    ) -> *mut pair<f64, usize> {
        rt::local!(v, __split_buffer_pair_f64_usize_4792);
        __split_buffer_pair_f64_usize_4792::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_pair_f64_usize_ad51::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_52ae::end(v as *mut __split_buffer_size_layout_52ae);
        allocator_traits::<allocator_pair_f64_usize>::construct_T_T_T_i32_ref_361::<allocator_pair_f64_usize, f64>(
            *__vector_layout_pair_f64_usize_ad51::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_52ae::__set_sentinel(v as *mut __split_buffer_size_layout_52ae, end);
        __vector_layout_pair_f64_usize_ad51::__Cr___relocate_T_1d32f::<__split_buffer_pair_f64_usize_4792>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_f64_i32(this: *mut Self, __args: f64, __args_2: i32) -> *mut pair<f64, usize> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_pair_f64_usize>::construct_T_T_T_i32_ref_361::<allocator_pair_f64_usize, f64>(
                *__vector_layout_pair_f64_usize_ad51::__alloc(&raw mut (*this).__layout_),
                __vector_layout_pair_f64_usize_ad51::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_pair_f64_usize_ad51::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_f64_i32(this, __args, __args_2);
        }
        __vector_layout_pair_f64_usize_ad51::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_eeb68 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_876b7(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    ) -> *mut __Cr_shared_ptr_TestInfo_32115 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_32115>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_32115>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_faff::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3f42::end(v as *mut __split_buffer_size_layout_3f42);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_32115>>::construct_21e0(
            *__vector_layout_faff::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3f42::__set_sentinel(v as *mut __split_buffer_size_layout_3f42, end);
        __vector_layout_faff::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_32115>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_cb7ee(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    ) -> *mut __Cr_shared_ptr_TestInfo_32115 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_32115>>::construct_21e0(
                *__vector_layout_faff::__alloc(&raw mut (*this).__layout_),
                __vector_layout_faff::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_faff::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_876b7(this, __args);
        }
        __vector_layout_faff::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_871e8 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_8d982(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            BytecodeVerifierForbiddenRuntimeFunctionTest,
            Runtime_FunctionId,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_48e9b>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_48e9b>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_18be::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_132c::end(v as *mut __split_buffer_size_layout_132c);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_48e9b>>::construct_2204(
            *__vector_layout_18be::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_132c::__set_sentinel(v as *mut __split_buffer_size_layout_132c, end);
        __vector_layout_18be::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_48e9b>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_4d580(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            BytecodeVerifierForbiddenRuntimeFunctionTest,
            Runtime_FunctionId,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_48e9b>>::construct_2204(
                *__vector_layout_18be::__alloc(&raw mut (*this).__layout_),
                __vector_layout_18be::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_18be::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_8d982(this, __args);
        }
        __vector_layout_18be::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_fdbed {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_e41e1(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    ) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4087>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_a4087>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8012::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_970a::end(v as *mut __split_buffer_size_layout_970a);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_a4087>>::construct_c811(
            *__vector_layout_8012::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_970a::__set_sentinel(v as *mut __split_buffer_size_layout_970a, end);
        __vector_layout_8012::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4087>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_22ecc(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    ) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_a4087>>::construct_c811(
                *__vector_layout_8012::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8012::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_8012::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_e41e1(this, __args);
        }
        __vector_layout_8012::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_57624 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_edfff(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    ) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ace03>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_ace03>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_932c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e274::end(v as *mut __split_buffer_size_layout_e274);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_ace03>>::construct_6477(
            *__vector_layout_932c::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e274::__set_sentinel(v as *mut __split_buffer_size_layout_e274, end);
        __vector_layout_932c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ace03>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_5ac10(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    ) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_ace03>>::construct_6477(
                *__vector_layout_932c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_932c::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_932c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_edfff(this, __args);
        }
        __vector_layout_932c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_2531f {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c9e99(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    ) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e1c50>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e1c50>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_c247::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e543::end(v as *mut __split_buffer_size_layout_e543);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e1c50>>::construct_bed1(
            *__vector_layout_c247::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e543::__set_sentinel(v as *mut __split_buffer_size_layout_e543, end);
        __vector_layout_c247::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e1c50>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_998d8(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    ) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e1c50>>::construct_bed1(
                *__vector_layout_c247::__alloc(&raw mut (*this).__layout_),
                __vector_layout_c247::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_c247::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c9e99(this, __args);
        }
        __vector_layout_c247::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_f577d {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1d848(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    ) -> *mut __Cr_shared_ptr_TestInfo_e090a {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e090a>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e090a>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_11b1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0036::end(v as *mut __split_buffer_size_layout_0036);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e090a>>::construct_964d(
            *__vector_layout_11b1::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0036::__set_sentinel(v as *mut __split_buffer_size_layout_0036, end);
        __vector_layout_11b1::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e090a>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_873e1(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    ) -> *mut __Cr_shared_ptr_TestInfo_e090a {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e090a>>::construct_964d(
                *__vector_layout_11b1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_11b1::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_11b1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1d848(this, __args);
        }
        __vector_layout_11b1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_1a3bf {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_dca80(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_70141 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_70141>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_70141>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9bf1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1376::end(v as *mut __split_buffer_size_layout_1376);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_70141>>::construct_25c5(
            *__vector_layout_9bf1::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1376::__set_sentinel(v as *mut __split_buffer_size_layout_1376, end);
        __vector_layout_9bf1::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_70141>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_c501c(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_70141 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_70141>>::construct_25c5(
                *__vector_layout_9bf1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9bf1::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_9bf1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_dca80(this, __args);
        }
        __vector_layout_9bf1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_d5991 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c98e2(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    ) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d1edd>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_d1edd>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8678::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f39a::end(v as *mut __split_buffer_size_layout_f39a);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_d1edd>>::construct_ce5c(
            *__vector_layout_8678::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f39a::__set_sentinel(v as *mut __split_buffer_size_layout_f39a, end);
        __vector_layout_8678::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d1edd>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_df9f9(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    ) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_d1edd>>::construct_ce5c(
                *__vector_layout_8678::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8678::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_8678::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c98e2(this, __args);
        }
        __vector_layout_8678::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_5d743 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_f6aa4(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    ) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_dd7a5>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_dd7a5>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_52a1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6309::end(v as *mut __split_buffer_size_layout_6309);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_dd7a5>>::construct_f2e3(
            *__vector_layout_52a1::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6309::__set_sentinel(v as *mut __split_buffer_size_layout_6309, end);
        __vector_layout_52a1::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_dd7a5>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_2a44e(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    ) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_dd7a5>>::construct_f2e3(
                *__vector_layout_52a1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_52a1::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_52a1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_f6aa4(this, __args);
        }
        __vector_layout_52a1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_a7ce3 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c576b(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    ) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_292c7>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_292c7>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_a6ec::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_acea::end(v as *mut __split_buffer_size_layout_acea);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_292c7>>::construct_f5e0(
            *__vector_layout_a6ec::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_acea::__set_sentinel(v as *mut __split_buffer_size_layout_acea, end);
        __vector_layout_a6ec::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_292c7>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_72b44(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    ) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_292c7>>::construct_f5e0(
                *__vector_layout_a6ec::__alloc(&raw mut (*this).__layout_),
                __vector_layout_a6ec::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_a6ec::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_c576b(this, __args);
        }
        __vector_layout_a6ec::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_2534f {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0c8cb(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    ) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b1149>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_b1149>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_1d68::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b465::end(v as *mut __split_buffer_size_layout_b465);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_b1149>>::construct_abcd(
            *__vector_layout_1d68::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b465::__set_sentinel(v as *mut __split_buffer_size_layout_b465, end);
        __vector_layout_1d68::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b1149>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_500b4(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    ) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_b1149>>::construct_abcd(
                *__vector_layout_1d68::__alloc(&raw mut (*this).__layout_),
                __vector_layout_1d68::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_1d68::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0c8cb(this, __args);
        }
        __vector_layout_1d68::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_f3df1 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_54ec6(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    ) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_58c94>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_58c94>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8bf8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0ae7::end(v as *mut __split_buffer_size_layout_0ae7);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_58c94>>::construct_7520(
            *__vector_layout_8bf8::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0ae7::__set_sentinel(v as *mut __split_buffer_size_layout_0ae7, end);
        __vector_layout_8bf8::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_58c94>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_f4436(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    ) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_58c94>>::construct_7520(
                *__vector_layout_8bf8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8bf8::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_8bf8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_54ec6(this, __args);
        }
        __vector_layout_8bf8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_70ab3 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_83eef(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            LoopUnrollingAnalyzerPartialUnrollTest,
            BoundedPartialLoop,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_47978 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_47978>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_47978>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8205::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5f43::end(v as *mut __split_buffer_size_layout_5f43);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_47978>>::construct_61e3(
            *__vector_layout_8205::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f43::__set_sentinel(v as *mut __split_buffer_size_layout_5f43, end);
        __vector_layout_8205::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_47978>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_96681(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            LoopUnrollingAnalyzerPartialUnrollTest,
            BoundedPartialLoop,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_47978 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_47978>>::construct_61e3(
                *__vector_layout_8205::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8205::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_8205::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_83eef(this, __args);
        }
        __vector_layout_8205::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_cdd26 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_56078(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            MachineType,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4fb9>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_a4fb9>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4002::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5e5d::end(v as *mut __split_buffer_size_layout_5e5d);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_a4fb9>>::construct_a9f3(
            *__vector_layout_4002::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5e5d::__set_sentinel(v as *mut __split_buffer_size_layout_5e5d, end);
        __vector_layout_4002::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4fb9>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_c1110(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            MachineType,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_a4fb9>>::construct_a9f3(
                *__vector_layout_4002::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4002::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_4002::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_56078(this, __args);
        }
        __vector_layout_4002::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_a3541 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_3f703(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            BinaryOperation,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_8fbc1>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_8fbc1>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_bd9b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6c23::end(v as *mut __split_buffer_size_layout_6c23);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_8fbc1>>::construct_bdea(
            *__vector_layout_bd9b::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6c23::__set_sentinel(v as *mut __split_buffer_size_layout_6c23, end);
        __vector_layout_bd9b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_8fbc1>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_197bc(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            BinaryOperation,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_8fbc1>>::construct_bdea(
                *__vector_layout_bd9b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_bd9b::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_bd9b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_3f703(this, __args);
        }
        __vector_layout_bd9b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_632c0 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_2eb8e(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_acf37>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_acf37>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ef49::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9c10::end(v as *mut __split_buffer_size_layout_9c10);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_acf37>>::construct_bd2f(
            *__vector_layout_ef49::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_9c10::__set_sentinel(v as *mut __split_buffer_size_layout_9c10, end);
        __vector_layout_ef49::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_acf37>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_defd6(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_acf37>>::construct_bd2f(
                *__vector_layout_ef49::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ef49::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_ef49::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_2eb8e(this, __args);
        }
        __vector_layout_ef49::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_6d519 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_d6005(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            MachInst2,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_e733f {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e733f>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e733f>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_1a30::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_be65::end(v as *mut __split_buffer_size_layout_be65);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e733f>>::construct_827b(
            *__vector_layout_1a30::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_be65::__set_sentinel(v as *mut __split_buffer_size_layout_be65, end);
        __vector_layout_1a30::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e733f>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_b4af7(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            MachInst2,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_e733f {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_e733f>>::construct_827b(
                *__vector_layout_1a30::__alloc(&raw mut (*this).__layout_),
                __vector_layout_1a30::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_1a30::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_d6005(this, __args);
        }
        __vector_layout_1a30::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_193a0 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_62d54(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorMemoryAccessTest,
            MemoryAccess,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_906d9>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_906d9>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_22b8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a5ba::end(v as *mut __split_buffer_size_layout_a5ba);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_906d9>>::construct_e162(
            *__vector_layout_22b8::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a5ba::__set_sentinel(v as *mut __split_buffer_size_layout_a5ba, end);
        __vector_layout_22b8::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_906d9>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_e97fc(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorMemoryAccessTest,
            MemoryAccess,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_906d9>>::construct_e162(
                *__vector_layout_22b8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_22b8::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_22b8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_62d54(this, __args);
        }
        __vector_layout_22b8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_4a03c {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_9cced(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    ) -> *mut __Cr_shared_ptr_TestInfo_36875 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_36875>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_36875>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b008::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d331::end(v as *mut __split_buffer_size_layout_d331);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_36875>>::construct_c9f5(
            *__vector_layout_b008::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d331::__set_sentinel(v as *mut __split_buffer_size_layout_d331, end);
        __vector_layout_b008::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_36875>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_a313b(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    ) -> *mut __Cr_shared_ptr_TestInfo_36875 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_36875>>::construct_c9f5(
                *__vector_layout_b008::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b008::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_b008::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_9cced(this, __args);
        }
        __vector_layout_b008::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_e28bd {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_7d791(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDArchShuffleTest,
            ArchShuffle,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ac99e>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_ac99e>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d855::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_49ad::end(v as *mut __split_buffer_size_layout_49ad);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_ac99e>>::construct_48f6(
            *__vector_layout_d855::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_49ad::__set_sentinel(v as *mut __split_buffer_size_layout_49ad, end);
        __vector_layout_d855::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ac99e>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_9d472(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDArchShuffleTest,
            ArchShuffle,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_ac99e>>::construct_48f6(
                *__vector_layout_d855::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d855::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_d855::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_7d791(this, __args);
        }
        __vector_layout_d855::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_20c2f {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_2ad77(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            OverflowBinopOp,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_d00de {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d00de>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_d00de>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_49bc::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1af0::end(v as *mut __split_buffer_size_layout_1af0);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_d00de>>::construct_7ea4(
            *__vector_layout_49bc::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1af0::__set_sentinel(v as *mut __split_buffer_size_layout_1af0, end);
        __vector_layout_49bc::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d00de>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_00311(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            OverflowBinopOp,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_d00de {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_d00de>>::construct_7ea4(
                *__vector_layout_49bc::__alloc(&raw mut (*this).__layout_),
                __vector_layout_49bc::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_49bc::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_2ad77(this, __args);
        }
        __vector_layout_49bc::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_fa185 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_12e60(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_03b8b>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_03b8b>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_afad::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b279::end(v as *mut __split_buffer_size_layout_b279);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_03b8b>>::construct_ff3d(
            *__vector_layout_afad::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b279::__set_sentinel(v as *mut __split_buffer_size_layout_b279, end);
        __vector_layout_afad::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_03b8b>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_758bc(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_03b8b>>::construct_ff3d(
                *__vector_layout_afad::__alloc(&raw mut (*this).__layout_),
                __vector_layout_afad::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_afad::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_12e60(this, __args);
        }
        __vector_layout_afad::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_b8bd5 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1384d(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            SwizzleConstants,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_f29e3>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_f29e3>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_5dbe::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b136::end(v as *mut __split_buffer_size_layout_b136);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_f29e3>>::construct_9001(
            *__vector_layout_5dbe::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b136::__set_sentinel(v as *mut __split_buffer_size_layout_b136, end);
        __vector_layout_5dbe::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_f29e3>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_4ca7a(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            SwizzleConstants,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_f29e3>>::construct_9001(
                *__vector_layout_5dbe::__alloc(&raw mut (*this).__layout_),
                __vector_layout_5dbe::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_5dbe::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1384d(this, __args);
        }
        __vector_layout_5dbe::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_0092b {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_ff96d(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    ) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_01db1>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_01db1>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8528::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_513d::end(v as *mut __split_buffer_size_layout_513d);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_01db1>>::construct_2501(
            *__vector_layout_8528::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_513d::__set_sentinel(v as *mut __split_buffer_size_layout_513d, end);
        __vector_layout_8528::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_01db1>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_b8f11(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    ) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_01db1>>::construct_2501(
                *__vector_layout_8528::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8528::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_8528::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_ff96d(this, __args);
        }
        __vector_layout_8528::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_9e897 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1c208(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    ) -> *mut __Cr_shared_ptr_TestInfo_26190 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_26190>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_26190>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_7355::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_edc7::end(v as *mut __split_buffer_size_layout_edc7);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_26190>>::construct_2ed1(
            *__vector_layout_7355::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_edc7::__set_sentinel(v as *mut __split_buffer_size_layout_edc7, end);
        __vector_layout_7355::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_26190>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_e1284(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    ) -> *mut __Cr_shared_ptr_TestInfo_26190 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_26190>>::construct_2ed1(
                *__vector_layout_7355::__alloc(&raw mut (*this).__layout_),
                __vector_layout_7355::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_7355::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_1c208(this, __args);
        }
        __vector_layout_7355::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_270d1 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_b6784(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_99cfa>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_99cfa>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_adb2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c93e::end(v as *mut __split_buffer_size_layout_c93e);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_99cfa>>::construct_228c(
            *__vector_layout_adb2::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c93e::__set_sentinel(v as *mut __split_buffer_size_layout_c93e, end);
        __vector_layout_adb2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_99cfa>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_724ed(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_99cfa>>::construct_228c(
                *__vector_layout_adb2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_adb2::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_adb2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_b6784(this, __args);
        }
        __vector_layout_adb2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_1d077 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0269a(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            tuple_ValueType_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_9a36f>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_9a36f>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3615::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3da7::end(v as *mut __split_buffer_size_layout_3da7);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_9a36f>>::construct_9952(
            *__vector_layout_3615::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3da7::__set_sentinel(v as *mut __split_buffer_size_layout_3da7, end);
        __vector_layout_3615::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_9a36f>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_15272(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            tuple_ValueType_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_9a36f>>::construct_9952(
                *__vector_layout_3615::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3615::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_3615::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0269a(this, __args);
        }
        __vector_layout_3615::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_e6c2f {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_21b19(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicRMWInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_89a4d>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_89a4d>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d738::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b25a::end(v as *mut __split_buffer_size_layout_b25a);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_89a4d>>::construct_233f(
            *__vector_layout_d738::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b25a::__set_sentinel(v as *mut __split_buffer_size_layout_b25a, end);
        __vector_layout_d738::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_89a4d>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_4db9d(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicRMWInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_89a4d>>::construct_233f(
                *__vector_layout_d738::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d738::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_d738::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_21b19(this, __args);
        }
        __vector_layout_d738::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_434f9 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_8baba(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_22a01>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_22a01>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d223::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5876::end(v as *mut __split_buffer_size_layout_5876);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_22a01>>::construct_c258(
            *__vector_layout_d223::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5876::__set_sentinel(v as *mut __split_buffer_size_layout_5876, end);
        __vector_layout_d223::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_22a01>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_51959(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_22a01>>::construct_c258(
                *__vector_layout_d223::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d223::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_d223::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_8baba(this, __args);
        }
        __vector_layout_d223::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_c208e {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_cb508(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_b693c {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b693c>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_b693c>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b696::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_20fc::end(v as *mut __split_buffer_size_layout_20fc);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_b693c>>::construct_8a29(
            *__vector_layout_b696::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_20fc::__set_sentinel(v as *mut __split_buffer_size_layout_20fc, end);
        __vector_layout_b696::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b693c>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_11253(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_b693c {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_b693c>>::construct_8a29(
                *__vector_layout_b696::__alloc(&raw mut (*this).__layout_),
                __vector_layout_b696::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_b696::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_cb508(this, __args);
        }
        __vector_layout_b696::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_88c5a {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_b66eb(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            ParameterizedMemoryProtectionTestWithSignalHandling,
            tuple_bool_bool,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_42626 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_42626>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_42626>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_76a9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0491::end(v as *mut __split_buffer_size_layout_0491);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_42626>>::construct_0df1(
            *__vector_layout_76a9::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0491::__set_sentinel(v as *mut __split_buffer_size_layout_0491, end);
        __vector_layout_76a9::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_42626>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_78e78(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<
            ParameterizedMemoryProtectionTestWithSignalHandling,
            tuple_bool_bool,
        >,
    ) -> *mut __Cr_shared_ptr_TestInfo_42626 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_42626>>::construct_0df1(
                *__vector_layout_76a9::__alloc(&raw mut (*this).__layout_),
                __vector_layout_76a9::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_76a9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_b66eb(this, __args);
        }
        __vector_layout_76a9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_4264b {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_36145(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    ) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_4a05c>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_4a05c>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fadb::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_27cb::end(v as *mut __split_buffer_size_layout_27cb);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_4a05c>>::construct_15bf(
            *__vector_layout_fadb::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_27cb::__set_sentinel(v as *mut __split_buffer_size_layout_27cb, end);
        __vector_layout_fadb::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_4a05c>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_3f1db(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    ) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_4a05c>>::construct_15bf(
                *__vector_layout_fadb::__alloc(&raw mut (*this).__layout_),
                __vector_layout_fadb::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_fadb::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_36145(this, __args);
        }
        __vector_layout_fadb::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_shared_ptr_TestInfo_1d6b5 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0843f(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_012c5>);
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_012c5>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9a60::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_cc04::end(v as *mut __split_buffer_size_layout_cc04);
        allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_012c5>>::construct_8a23(
            *__vector_layout_9a60::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_cc04::__set_sentinel(v as *mut __split_buffer_size_layout_cc04, end);
        __vector_layout_9a60::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_012c5>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_TestInfo_ptr_TestInfo_ptr_ref_1091_dfd2b(
        this: *mut Self,
        __args: *mut *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    ) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_shared_ptr_TestInfo_012c5>>::construct_8a23(
                *__vector_layout_9a60::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9a60::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_9a60::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_TestInfo_ptr_TestInfo_ptr_ref_1060_0843f(this, __args);
        }
        __vector_layout_9a60::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_CustomSpaceBase {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_bb0f(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_6c03(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_2d95(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_f65c(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_b795(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_9483(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_eadf(
        this: *mut Self,
        __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_5a54(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_CustomSpace1(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpace1,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_b5c0(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_CustomSpace2(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpace2,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_ba0a(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_CustomSpaceForTest(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpaceForTest,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_3c88(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3de2(
        this: *mut Self,
        __args: *mut unique_ptr_DefaultCompactableCustomSpace,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_bd59(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ac1a(
        this: *mut Self,
        __args: *mut unique_ptr_NotCompactableCustomSpace,
    ) -> *mut unique_ptr_CustomSpaceBase {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>);
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_82bb(
            *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
        __vector_layout_d93b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_8ba5(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_6c03(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_bb0f(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_8085(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_f65c(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_2d95(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_2ae9(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_9483(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_b795(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_4ad0(
        this: *mut Self,
        __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_5a54(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_eadf(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_unique_ptr_CustomSpace1(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpace1,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_b5c0(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_unique_ptr_CustomSpace1(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_unique_ptr_CustomSpace2(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpace2,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_ba0a(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_unique_ptr_CustomSpace2(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_unique_ptr_CustomSpaceForTest(
        this: *mut Self,
        __args: *mut unique_ptr_CustomSpaceForTest,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_3c88(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_unique_ptr_CustomSpaceForTest(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_f94f(
        this: *mut Self,
        __args: *mut unique_ptr_DefaultCompactableCustomSpace,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_bd59(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_3de2(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_9044(
        this: *mut Self,
        __args: *mut unique_ptr_NotCompactableCustomSpace,
    ) -> *mut unique_ptr_CustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::construct_82bb(
                *__vector_layout_d93b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_d93b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ac1a(this, __args);
        }
        __vector_layout_d93b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_vector_u16 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_95b0(
        this: *mut Self,
        __args: *mut __wrap_iter<*const u16>,
        __args_2: *mut __wrap_iter<*const u16>,
    ) -> *mut vector_u16 {
        rt::local!(v, __Cr___split_buffer_03b59<vector_u16>);
        __Cr___split_buffer_03b59::<vector_u16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_vector_u16_allocator_vector_u16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_affa::end(v as *mut __split_buffer_size_layout_affa);
        allocator_traits::<allocator<vector_u16>>::construct_vector_u16_7d49(
            *__vector_layout_vector_u16_allocator_vector_u16::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_affa::__set_sentinel(v as *mut __split_buffer_size_layout_affa, end);
        __vector_layout_vector_u16_allocator_vector_u16::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<vector_u16>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_fd40(
        this: *mut Self,
        __args: *mut __wrap_iter<*const u16>,
        __args_2: *mut __wrap_iter<*const u16>,
    ) -> *mut vector_u16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<vector_u16>>::construct_vector_u16_7d49(
                *__vector_layout_vector_u16_allocator_vector_u16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_vector_u16_allocator_vector_u16::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __vector_layout_vector_u16_allocator_vector_u16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_95b0(this, __args, __args_2);
        }
        __vector_layout_vector_u16_allocator_vector_u16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ConstantOperand {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_def54(
        this: *mut Self,
        __args: i32,
    ) -> *mut ConstantOperand {
        rt::local!(v, __Cr___split_buffer_03b59<ConstantOperand>);
        __Cr___split_buffer_03b59::<ConstantOperand>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ConstantOperand_adf6::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ff35::end(v as *mut __split_buffer_size_layout_ff35);
        allocator_traits::<allocator<ConstantOperand>>::construct_ConstantOperand_i32_ref_0(
            *__vector_layout_ConstantOperand_adf6::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ff35::__set_sentinel(v as *mut __split_buffer_size_layout_ff35, end);
        __vector_layout_ConstantOperand_adf6::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<ConstantOperand>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i32_ref_i32_ref_1091_890c4(this: *mut Self, __args: i32) -> *mut ConstantOperand {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ConstantOperand>>::construct_ConstantOperand_i32_ref_0(
                *__vector_layout_ConstantOperand_adf6::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ConstantOperand_adf6::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ConstantOperand_adf6::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i32_ref_i32_ref_1060_def54(this, __args);
        }
        __vector_layout_ConstantOperand_adf6::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_PersistentMap_i32_i32 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Zone_ptr(
        this: *mut Self,
        __args: *mut Zone,
    ) -> *mut compiler_PersistentMap_7814f<i32> {
        rt::local!(v, __Cr___split_buffer_03b59<compiler_PersistentMap_7814f<i32>>);
        __Cr___split_buffer_03b59::<compiler_PersistentMap_7814f<i32>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e5cb::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e74d::end(v as *mut __split_buffer_size_layout_e74d);
        allocator_traits_allocator_PersistentMap_i32_i32::construct_PersistentMap_i32_i32_Zone_ptr_0(
            *__vector_layout_e5cb::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e74d::__set_sentinel(v as *mut __split_buffer_size_layout_e74d, end);
        __vector_layout_e5cb::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<compiler_PersistentMap_7814f<i32>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Zone_ptr(this: *mut Self, __args: *mut Zone) -> *mut compiler_PersistentMap_7814f<i32> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_PersistentMap_i32_i32::construct_PersistentMap_i32_i32_Zone_ptr_0(
                *__vector_layout_e5cb::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e5cb::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_e5cb::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Zone_ptr(this, __args);
        }
        __vector_layout_e5cb::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmElemSegment {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Status_fc35(
        this: *mut Self,
        __args: WasmElemSegment_Status,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: IndependentHeapType,
        __args_4: WasmElemSegment_ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment {
        rt::local!(v, __Cr___split_buffer_03b59<WasmElemSegment>);
        __Cr___split_buffer_03b59::<WasmElemSegment>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_02cb::end(v as *mut __split_buffer_size_layout_02cb);
        allocator_traits::<allocator<WasmElemSegment>>::construct_WasmElemSegment_aee8(
            *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        end = end.add(1);
        __split_buffer_size_layout_02cb::__set_sentinel(v as *mut __split_buffer_size_layout_02cb, end);
        __vector_layout_WasmElemSegment_d448::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmElemSegment>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Status_bb37(
        this: *mut Self,
        __args: WasmElemSegment_Status,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: ValueType,
        __args_4: WasmElemSegment_ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment {
        rt::local!(v, __Cr___split_buffer_03b59<WasmElemSegment>);
        __Cr___split_buffer_03b59::<WasmElemSegment>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_02cb::end(v as *mut __split_buffer_size_layout_02cb);
        allocator_traits::<allocator<WasmElemSegment>>::construct_WasmElemSegment_fd54(
            *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        end = end.add(1);
        __split_buffer_size_layout_02cb::__set_sentinel(v as *mut __split_buffer_size_layout_02cb, end);
        __vector_layout_WasmElemSegment_d448::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmElemSegment>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Status_a688(
        this: *mut Self,
        __args: WasmElemSegment_Status,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: IndependentHeapType,
        __args_4: WasmElemSegment_ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmElemSegment>>::construct_WasmElemSegment_aee8(
                *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmElemSegment_d448::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
                __args_6,
            );
            __vector_layout_WasmElemSegment_d448::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Status_fc35(this, __args, __args_2, __args_3, __args_4, __args_5, __args_6);
        }
        __vector_layout_WasmElemSegment_d448::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_Status_b599(
        this: *mut Self,
        __args: WasmElemSegment_Status,
        __args_2: StrongAlias<SharedFlagTag, bool>,
        __args_3: ValueType,
        __args_4: WasmElemSegment_ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmElemSegment>>::construct_WasmElemSegment_fd54(
                *__vector_layout_WasmElemSegment_d448::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmElemSegment_d448::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
                __args_6,
            );
            __vector_layout_WasmElemSegment_d448::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Status_bb37(this, __args, __args_2, __args_3, __args_4, __args_5, __args_6);
        }
        __vector_layout_WasmElemSegment_d448::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_WasmTag {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_a83b(
        this: *mut Self,
        __args: *mut Signature<ValueType>,
        __args_2: ModuleTypeIndex,
    ) -> *mut WasmTag {
        rt::local!(v, __Cr___split_buffer_03b59<WasmTag>);
        __Cr___split_buffer_03b59::<WasmTag>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c7cd::end(v as *mut __split_buffer_size_layout_c7cd);
        allocator_traits::<allocator<WasmTag>>::construct_WasmTag_1a30(
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_c7cd::__set_sentinel(v as *mut __split_buffer_size_layout_c7cd, end);
        __vector_layout_WasmTag_allocator_WasmTag::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmTag>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_742b(
        this: *mut Self,
        __args: *mut Signature<ValueType>,
        __args_2: ModuleTypeIndex,
    ) -> *mut WasmTag {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmTag>>::construct_WasmTag_1a30(
                *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmTag_allocator_WasmTag::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_WasmTag_allocator_WasmTag::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_a83b(this, __args, __args_2);
        }
        __vector_layout_WasmTag_allocator_WasmTag::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}
