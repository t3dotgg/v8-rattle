// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: flat_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `flat_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`.
//
// `flat_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_map.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList_ed9f;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_String_};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_MaybeSnapshot, FieldValuesTable_Snapshot, Key, SnapshotTableKey_0019,
    SnapshotTableKey_MapMaskAndOr_NoKeyData, SnapshotTableKey_ValueNode_ptr_NoKeyData,
    SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData, SnapshotTable_ValueNode_ptr_Snapshot,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
use crate::src::copies::lib::__functional::operations::{
    equal_to_BlockIndex, equal_to_MemoryAddress, equal_to_ObjectField, equal_to_OpIndex, equal_to_V_String_,
    equal_to_i32, equal_to_pair_OpIndex_i32, equal_to_u32,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_pair_const_i32_GapMoveTargets_2589d, __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
    __Cr_allocator_pair_const_i32_GapMoveTargets_3669b, allocator_1d69, allocator_1ef3, allocator_4abe, allocator_5983,
    allocator_684c, allocator_8e21, allocator_bcf2, allocator_d3c4, allocator_pair_const_BasePage_ptr_isize,
    allocator_pair_const_NodeBase_ptr_NodeInfo, allocator_pair_const_WasmCodePointer_u32,
    allocator_pair_const_i32_HeapEntry_ptr, allocator_pair_const_string_HeapEntry_ptr,
    allocator_pair_const_u32_HeapEntry_ptr, allocator_pair_const_u32_RegallocLoopInfo,
    allocator_pair_const_u32_Snapshot,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::src::copies::lib::__optional::optional::optional_ZoneVector_pair_Variable_OpIndex;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_AllocateOp_ptr_u32_4874b, __Cr_pair_const_AstRawString_ptr_i32_f9723,
    __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca, __Cr_pair_const_OpIndex_BaseData_24360,
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_4f041,
    __Cr_pair_const_i32_GapMoveTargets_a75c9, __Cr_pair_iterator_bool_01fe7, __Cr_pair_iterator_bool_030b1,
    __Cr_pair_iterator_bool_15f7a, __Cr_pair_iterator_bool_2bf16, __Cr_pair_iterator_bool_2d4fc,
    __Cr_pair_iterator_bool_411a8, __Cr_pair_iterator_bool_41c72, __Cr_pair_iterator_bool_53a16,
    __Cr_pair_iterator_bool_6266b, __Cr_pair_iterator_bool_646ed, __Cr_pair_iterator_bool_6612e,
    __Cr_pair_iterator_bool_81ff6, __Cr_pair_iterator_bool_8ce0f, __Cr_pair_iterator_bool_95f45,
    __Cr_pair_iterator_bool_9debe, __Cr_pair_iterator_bool_a006f, __Cr_pair_iterator_bool_a3036,
    __Cr_pair_iterator_bool_b212c, __Cr_pair_iterator_bool_b29af, __Cr_pair_iterator_bool_babf6,
    __Cr_pair_iterator_bool_bf394, __Cr_pair_iterator_bool_c787b, __Cr_pair_iterator_bool_ce12d,
    __Cr_pair_iterator_bool_cefbe, __Cr_pair_iterator_bool_d41d8, __Cr_pair_iterator_bool_e3ccd,
    __Cr_pair_iterator_bool_e6929, __Cr_pair_iterator_bool_eb07a, __Cr_pair_iterator_bool_ed246,
    __Cr_pair_iterator_bool_fc32b, __Cr_pair_iterator_bool_ff541, pair_0f8d, pair_1028, pair_1880, pair_30cd,
    pair_36f9, pair_3fd4, pair_43c8, pair_48b0, pair_4984, pair_49fb, pair_61f4, pair_6e77, pair_71a7, pair_8932,
    pair_895c, pair_ElidedStringPart_2c67, pair_MemoryAddress_3e64, pair_ObjectField_Key, pair_OpIndex_6a5b,
    pair_OpIndex_BaseData, pair_OpIndex_bb46, pair_OpIndex_fc65, pair_OpIndex_i32, pair_Register_i32,
    pair_V_String__9a23, pair_a287, pair_a4f4, pair_af3d, pair_b2d4, pair_b972, pair_const_BasePage_ptr_isize,
    pair_const_BlockIndex_035c, pair_const_Block_ptr_BlockPhis, pair_const_NodeBase_ptr_Snapshot,
    pair_const_ObjectField_Key, pair_const_OpIndex_0ba2, pair_const_OpIndex_22af, pair_const_OpIndex_54da,
    pair_const_OpIndex_BlockIndex, pair_const_OpIndex_Deduplicator_ptr, pair_const_OpIndex_ZoneVector_OpIndex,
    pair_const_Phi_ptr_0bc8, pair_const_Phi_ptr_Phi_ptr, pair_const_V_String__c781, pair_const_ValueNode_ptr_isize,
    pair_const_WasmCodePointer_u32, pair_const_i32_9ae8, pair_const_i32_HeapEntry_ptr, pair_const_string_HeapEntry_ptr,
    pair_const_u32_HeapEntry_ptr, pair_const_u32_RegallocLoopInfo, pair_const_u32_Snapshot, pair_const_u32_u32,
    pair_const_usize_Handle_HeapNumber, pair_d024, pair_d9f1, pair_e08c, pair_i32_1389, pair_u32_u32,
    pair_usize_Handle_HeapNumber,
};
use crate::src::copies::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
use crate::src::copies::lib::tuple::{
    __Cr_tuple_AllocateOp_ptr_ref_28f9e, __Cr_tuple_AllocateOp_ptr_ref_95c9f, __Cr_tuple_BasicBlock_ptr_ref_6e816,
    __Cr_tuple_BasicBlock_ptr_ref_f136f, __Cr_tuple_BasicBlock_ptr_ref_feb13,
    __Cr_tuple_InlinedAllocation_ptr_ref_59b71, __Cr_tuple_Isolate_ptr_ref_f22b8, __Cr_tuple_OpIndex_ref_edc3d,
    __Cr_tuple_Phi_ptr_ref_a99c0, __Cr_tuple_Phi_ptr_ref_dabd2, __Cr_tuple_ValueNode_ptr_ref_a0eaa,
    __Cr_tuple_ValueNode_ptr_ref_f9667, __Cr_tuple_i32_ref_42602, tuple_BlockIndex_ref, tuple_NodeBase_ptr_ref,
    tuple_Tagged_HeapObject_ref,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_0021, DecomposePair_004d, DecomposePair_004f, DecomposePair_0113, DecomposePair_0218,
    DecomposePair_02aa, DecomposePair_02d1, DecomposePair_03d7, DecomposePair_04bf, DecomposePair_053d,
    DecomposePair_0560, DecomposePair_05fe, DecomposePair_0814, DecomposePair_088f, DecomposePair_0894,
    DecomposePair_08c3, DecomposePair_0995, DecomposePair_09bd, DecomposePair_09e6, DecomposePair_0a1f,
    DecomposePair_0aa8, DecomposePair_0b9c, DecomposePair_0bec, DecomposePair_0bfe, DecomposePair_0c5d,
    DecomposePair_0c73, DecomposePair_0d27, DecomposePair_0d3f, DecomposePair_0ec4, DecomposePair_0f08,
    DecomposePair_0fd1, DecomposePair_106b, DecomposePair_112d, DecomposePair_1172, DecomposePair_11a0,
    DecomposePair_11cb, DecomposePair_1223, DecomposePair_12e0, DecomposePair_1352, DecomposePair_1448,
    DecomposePair_1458, DecomposePair_14f5, DecomposePair_153c, DecomposePair_1580, DecomposePair_15f7,
    DecomposePair_15fb, DecomposePair_1669, DecomposePair_1689, DecomposePair_16c2, DecomposePair_16fb,
    DecomposePair_1707, DecomposePair_1756, DecomposePair_1793, DecomposePair_1839, DecomposePair_18aa,
    DecomposePair_18d9, DecomposePair_19d5, DecomposePair_19f5, DecomposePair_1bab, DecomposePair_1bd0,
    DecomposePair_1bdf, DecomposePair_1c20, DecomposePair_1c28, DecomposePair_1c5d, DecomposePair_1f71,
    DecomposePair_1f94, DecomposePair_2000, DecomposePair_2085, DecomposePair_20a1, DecomposePair_20a4,
    DecomposePair_22be, DecomposePair_22ea, DecomposePair_230c, DecomposePair_2355, DecomposePair_237c,
    DecomposePair_23c9, DecomposePair_248d, DecomposePair_2590, DecomposePair_2594, DecomposePair_269d,
    DecomposePair_26b8, DecomposePair_2731, DecomposePair_2731_EqualElement_Int32ShiftRight_ptr_Eq_ref,
    DecomposePair_2791, DecomposePair_27df, DecomposePair_27e7, DecomposePair_2829, DecomposePair_28ca,
    DecomposePair_2913, DecomposePair_2921, DecomposePair_29e7, DecomposePair_2a5c, DecomposePair_2ab0,
    DecomposePair_2b59, DecomposePair_2c95, DecomposePair_2ccf, DecomposePair_2d1e, DecomposePair_2d54,
    DecomposePair_2e31, DecomposePair_2eec, DecomposePair_2ef0, DecomposePair_2f38, DecomposePair_2f8f,
    DecomposePair_3052, DecomposePair_30b8, DecomposePair_30c4, DecomposePair_3199, DecomposePair_343d,
    DecomposePair_3469, DecomposePair_34c9, DecomposePair_34cf, DecomposePair_359c, DecomposePair_3652,
    DecomposePair_3711, DecomposePair_3747, DecomposePair_380e, DecomposePair_38e7, DecomposePair_391b,
    DecomposePair_3946, DecomposePair_397d, DecomposePair_3993, DecomposePair_3a14, DecomposePair_3ad2,
    DecomposePair_3b2a, DecomposePair_3b56, DecomposePair_3b5e, DecomposePair_3c8b, DecomposePair_3cb9,
    DecomposePair_3cd9, DecomposePair_3d35, DecomposePair_3ed4, DecomposePair_3edc, DecomposePair_3f2c,
    DecomposePair_3f9c, DecomposePair_401b, DecomposePair_4036, DecomposePair_4068, DecomposePair_4120,
    DecomposePair_41f3, DecomposePair_4252, DecomposePair_4335, DecomposePair_43c2, DecomposePair_4611,
    DecomposePair_46b9, DecomposePair_46c3, DecomposePair_4736, DecomposePair_483e, DecomposePair_4880,
    DecomposePair_48c0, DecomposePair_48ca, DecomposePair_4946, DecomposePair_4a12, DecomposePair_4acb,
    DecomposePair_4b99, DecomposePair_4be5, DecomposePair_4cd3, DecomposePair_4d1e, DecomposePair_4d49,
    DecomposePair_4d4d, DecomposePair_4d82, DecomposePair_4e29, DecomposePair_4ef2, DecomposePair_4f0b,
    DecomposePair_4f30, DecomposePair_4f64, DecomposePair_4f7b, DecomposePair_4fea, DecomposePair_5055,
    DecomposePair_5156, DecomposePair_5241, DecomposePair_5259, DecomposePair_53b0, DecomposePair_54d6,
    DecomposePair_550b, DecomposePair_5577, DecomposePair_5600, DecomposePair_565c, DecomposePair_5795,
    DecomposePair_5801, DecomposePair_5991, DecomposePair_59e5, DecomposePair_5a95, DecomposePair_5b34,
    DecomposePair_5b9a, DecomposePair_5bb1, DecomposePair_5c26, DecomposePair_5c2e, DecomposePair_5ced,
    DecomposePair_5d04, DecomposePair_5d4a, DecomposePair_5d71, DecomposePair_5dcd, DecomposePair_5dec,
    DecomposePair_5e34, DecomposePair_5e80, DecomposePair_5e8a, DecomposePair_5ee9, DecomposePair_5ef6,
    DecomposePair_61e8, DecomposePair_6202, DecomposePair_628c, DecomposePair_62a8, DecomposePair_635c,
    DecomposePair_63a9, DecomposePair_643d, DecomposePair_6461, DecomposePair_64e2, DecomposePair_6515,
    DecomposePair_657f, DecomposePair_6603, DecomposePair_6670, DecomposePair_66b5, DecomposePair_67ce,
    DecomposePair_6852, DecomposePair_687d, DecomposePair_694d, DecomposePair_6952, DecomposePair_69be,
    DecomposePair_6ab6, DecomposePair_6af3, DecomposePair_6b49, DecomposePair_6b8f, DecomposePair_6bc5,
    DecomposePair_6c0a, DecomposePair_6c57, DecomposePair_6cd4, DecomposePair_6d1c, DecomposePair_6ed5,
    DecomposePair_6fd6, DecomposePair_70e9, DecomposePair_7114, DecomposePair_713e, DecomposePair_717d,
    DecomposePair_71ac, DecomposePair_71f5, DecomposePair_7295, DecomposePair_72bd, DecomposePair_7320,
    DecomposePair_741b, DecomposePair_74eb, DecomposePair_773c, DecomposePair_774b, DecomposePair_77af,
    DecomposePair_790f, DecomposePair_792f, DecomposePair_7933, DecomposePair_7a29, DecomposePair_7a3e,
    DecomposePair_7ac0, DecomposePair_7ac9, DecomposePair_7acc, DecomposePair_7b4e, DecomposePair_7bd8,
    DecomposePair_7c05, DecomposePair_7c20, DecomposePair_7c29, DecomposePair_7cb0, DecomposePair_7ece,
    DecomposePair_7ed5, DecomposePair_7f14, DecomposePair_7f84, DecomposePair_7fb0, DecomposePair_7fd5,
    DecomposePair_8042, DecomposePair_8080, DecomposePair_80b6, DecomposePair_8119, DecomposePair_8139,
    DecomposePair_81ba, DecomposePair_834a, DecomposePair_838a, DecomposePair_83c6, DecomposePair_83c8,
    DecomposePair_83e9, DecomposePair_83ec, DecomposePair_84be, DecomposePair_8718, DecomposePair_8723,
    DecomposePair_874f, DecomposePair_875a, DecomposePair_8771, DecomposePair_8815, DecomposePair_881b,
    DecomposePair_8926, DecomposePair_898a, DecomposePair_8a41, DecomposePair_8b48, DecomposePair_8baf,
    DecomposePair_8c37, DecomposePair_8c5c, DecomposePair_8c86, DecomposePair_8cc7, DecomposePair_8d70,
    DecomposePair_8d80, DecomposePair_8d87, DecomposePair_8d89, DecomposePair_8db3, DecomposePair_8df1,
    DecomposePair_8e10, DecomposePair_8e29, DecomposePair_8e31, DecomposePair_8fe0, DecomposePair_8feb,
    DecomposePair_907c, DecomposePair_90dd, DecomposePair_90e2, DecomposePair_91cb, DecomposePair_9277,
    DecomposePair_93d9, DecomposePair_9424, DecomposePair_9435, DecomposePair_9465, DecomposePair_94b9,
    DecomposePair_94c5, DecomposePair_9534, DecomposePair_958e, DecomposePair_95f6, DecomposePair_968d,
    DecomposePair_9698, DecomposePair_9699, DecomposePair_9728, DecomposePair_975f, DecomposePair_9843,
    DecomposePair_988b, DecomposePair_98a9, DecomposePair_98fd, DecomposePair_99ea, DecomposePair_9a47,
    DecomposePair_9a87, DecomposePair_9b35, DecomposePair_9b3e, DecomposePair_9b4c, DecomposePair_9b77,
    DecomposePair_9b80, DecomposePair_9d76, DecomposePair_9e0d, DecomposePair_9e19,
    DecomposePair_EmplaceDecomposable_pair_u32_u32, DecomposePair_EmplaceDecomposable_u32_Snapshot,
    DecomposePair_EmplaceDecomposable_u32_Zone_ptr, DecomposePair_a04d, DecomposePair_a1f2, DecomposePair_a2cd,
    DecomposePair_a32f, DecomposePair_a389, DecomposePair_a418, DecomposePair_a464, DecomposePair_a4dd,
    DecomposePair_a56c, DecomposePair_a641, DecomposePair_a691, DecomposePair_a6fd, DecomposePair_a787,
    DecomposePair_a83a, DecomposePair_a910, DecomposePair_a94e, DecomposePair_aa30, DecomposePair_aa50,
    DecomposePair_aa8e, DecomposePair_aaed, DecomposePair_aaf4, DecomposePair_abf9, DecomposePair_acf4,
    DecomposePair_ad20, DecomposePair_ad32, DecomposePair_add5, DecomposePair_ae7d, DecomposePair_af05,
    DecomposePair_b004, DecomposePair_b019, DecomposePair_b032, DecomposePair_b0a1, DecomposePair_b1aa,
    DecomposePair_b1bc, DecomposePair_b1cf, DecomposePair_b333, DecomposePair_b35b, DecomposePair_b36d,
    DecomposePair_b375, DecomposePair_b4da, DecomposePair_b512, DecomposePair_b532, DecomposePair_b579,
    DecomposePair_b667, DecomposePair_b767, DecomposePair_b85d, DecomposePair_b942, DecomposePair_b97e,
    DecomposePair_b9dc, DecomposePair_bb88, DecomposePair_bbbb, DecomposePair_bbd5, DecomposePair_bc46,
    DecomposePair_c040, DecomposePair_c147, DecomposePair_c2b6, DecomposePair_c2f6, DecomposePair_c472,
    DecomposePair_c4e8, DecomposePair_c5b1, DecomposePair_c64d, DecomposePair_c707, DecomposePair_c783,
    DecomposePair_c7ca, DecomposePair_c86e, DecomposePair_c935, DecomposePair_c9a4, DecomposePair_cb02,
    DecomposePair_cbd4, DecomposePair_cc2d, DecomposePair_cc5c, DecomposePair_cc7f, DecomposePair_cc99,
    DecomposePair_cd98, DecomposePair_cdd1, DecomposePair_cffb, DecomposePair_d027, DecomposePair_d0cc,
    DecomposePair_d1ac, DecomposePair_d299, DecomposePair_d348, DecomposePair_d3da, DecomposePair_d412,
    DecomposePair_d4e1, DecomposePair_d4f1, DecomposePair_d501, DecomposePair_d54b, DecomposePair_d5c1,
    DecomposePair_d5da, DecomposePair_d620, DecomposePair_d656, DecomposePair_d7e6, DecomposePair_d80d,
    DecomposePair_d8c2, DecomposePair_d92d, DecomposePair_d939, DecomposePair_d988, DecomposePair_d9b0,
    DecomposePair_d9c3, DecomposePair_da21, DecomposePair_dab1, DecomposePair_dac1, DecomposePair_db71,
    DecomposePair_db7a, DecomposePair_dc21, DecomposePair_dd2c, DecomposePair_dd3a, DecomposePair_dde8,
    DecomposePair_dea8, DecomposePair_dec2, DecomposePair_dfca, DecomposePair_e08e, DecomposePair_e0f0,
    DecomposePair_e0fd, DecomposePair_e19a, DecomposePair_e19e, DecomposePair_e1f9, DecomposePair_e20f,
    DecomposePair_e238, DecomposePair_e474, DecomposePair_e4df, DecomposePair_e4eb, DecomposePair_e530,
    DecomposePair_e55d, DecomposePair_e570, DecomposePair_e5d8, DecomposePair_e699, DecomposePair_e6bd,
    DecomposePair_e76c, DecomposePair_e7dc, DecomposePair_e83c, DecomposePair_e960, DecomposePair_ea16,
    DecomposePair_ea84, DecomposePair_ea8d, DecomposePair_ea8f, DecomposePair_eabf, DecomposePair_eb56,
    DecomposePair_ebca, DecomposePair_ec5e, DecomposePair_ecdb, DecomposePair_ef10, DecomposePair_efb6,
    DecomposePair_efd2, DecomposePair_f069, DecomposePair_f0ec, DecomposePair_f100, DecomposePair_f10a,
    DecomposePair_f1cb, DecomposePair_f1d0, DecomposePair_f227, DecomposePair_f2de, DecomposePair_f3bb,
    DecomposePair_f530, DecomposePair_f547, DecomposePair_f5d3, DecomposePair_f6a1, DecomposePair_f6b9,
    DecomposePair_f77f, DecomposePair_f815, DecomposePair_f8fb, DecomposePair_f997, DecomposePair_f99c,
    DecomposePair_fa35, DecomposePair_fa4e, DecomposePair_fb06, DecomposePair_fb96, DecomposePair_fba1,
    DecomposePair_fbc3, DecomposePair_fc04, DecomposePair_fc58, DecomposePair_fcbc, DecomposePair_fd49,
    DecomposePair_fd75, DecomposePair_fd97, DecomposePair_fdfe, DecomposePair_ff22, DecomposePair_ff44,
    DecomposePair_ff88, DecomposePair_ff94, DecomposePair_ffbc, EqualElement_02a9, EqualElement_036b,
    EqualElement_05e9, EqualElement_0b6c, EqualElement_0f82, EqualElement_148a, EqualElement_14aa, EqualElement_1edc,
    EqualElement_2019, EqualElement_22a5, EqualElement_22c8, EqualElement_2435, EqualElement_246a, EqualElement_2e17,
    EqualElement_2fa6, EqualElement_30f6, EqualElement_3645, EqualElement_378c, EqualElement_3ed3, EqualElement_407e,
    EqualElement_46c1, EqualElement_4786, EqualElement_4b9b, EqualElement_4dfc, EqualElement_4e33, EqualElement_4e3c,
    EqualElement_5428, EqualElement_579a, EqualElement_5a27, EqualElement_622d, EqualElement_6316, EqualElement_6eb7,
    EqualElement_70b4, EqualElement_75e6, EqualElement_77b5, EqualElement_78cc, EqualElement_7a71, EqualElement_7d3b,
    EqualElement_83ce, EqualElement_8811, EqualElement_8829, EqualElement_886e, EqualElement_8909, EqualElement_8bc1,
    EqualElement_9082, EqualElement_90c3, EqualElement_976c, EqualElement_99f6, EqualElement_9ae6, EqualElement_9cc8,
    EqualElement_Abort_ptr_Eq, EqualElement_AllocateElementsArray_ptr_Eq, EqualElement_AllocationBlock_ptr_Eq,
    EqualElement_ArgumentsElements_ptr_Eq, EqualElement_ArgumentsLength_ptr_Eq, EqualElement_AssertInt32_ptr_Eq,
    EqualElement_AssertPeeled_ptr_Eq, EqualElement_AssertRangeFloat64_ptr_Eq, EqualElement_AssertRangeInt32_ptr_Eq,
    EqualElement_AssumeMap_ptr_Eq, EqualElement_AssumeType_ptr_Eq, EqualElement_BasePage_ptr_Eq,
    EqualElement_BasicBlock_ptr_Eq, EqualElement_BigIntBinaryOperation_ptr_Eq, EqualElement_BigIntCompare_ptr_Eq,
    EqualElement_BigIntNegate_ptr_Eq, EqualElement_BlockIndex_equal_to_BlockIndex, EqualElement_Block_ptr_Eq,
    EqualElement_BranchIfFloat64Compare_ptr_Eq, EqualElement_BranchIfFloat64IsHole_ptr_Eq,
    EqualElement_BranchIfInt32Compare_ptr_Eq, EqualElement_BranchIfJSReceiver_ptr_Eq,
    EqualElement_BranchIfReferenceEqual_ptr_Eq, EqualElement_BranchIfRootConstant_ptr_Eq,
    EqualElement_BranchIfSmi_ptr_Eq, EqualElement_BranchIfToBooleanTrue_ptr_Eq,
    EqualElement_BranchIfTypedArrayBounds_ptr_Eq, EqualElement_BranchIfUint32Compare_ptr_Eq,
    EqualElement_BranchIfUndefinedOrNull_ptr_Eq, EqualElement_BranchIfUndetectable_ptr_Eq,
    EqualElement_BuiltinStringFromCharCode_ptr_Eq, EqualElement_CallBuiltin_ptr_Eq,
    EqualElement_CallForwardVarargs_ptr_Eq, EqualElement_CallKnownApiFunction_ptr_Eq,
    EqualElement_CallKnownBuiltin_ptr_Eq, EqualElement_CallKnownJSFunction_ptr_Eq, EqualElement_CallRuntime_ptr_Eq,
    EqualElement_CallSelf_ptr_Eq, EqualElement_CallWithArrayLike_ptr_Eq, EqualElement_CallWithSpread_ptr_Eq,
    EqualElement_Call_ptr_Eq, EqualElement_ChangeInt32ToFloat64_ptr_Eq, EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
    EqualElement_ChangeIntPtrToFloat64_ptr_Eq, EqualElement_ChangeUint32ToFloat64_ptr_Eq,
    EqualElement_CheckConstructResult_ptr_Eq, EqualElement_CheckDetectableCallable_ptr_Eq,
    EqualElement_CheckDynamicValue_ptr_Eq, EqualElement_CheckFloat64IsSmi_ptr_Eq,
    EqualElement_CheckFloat64SameValue_ptr_Eq, EqualElement_CheckHeapObject_ptr_Eq,
    EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq, EqualElement_CheckHomomorphicMap_ptr_Eq,
    EqualElement_CheckInstanceType_ptr_Eq, EqualElement_CheckInt32Condition_ptr_Eq,
    EqualElement_CheckInt32IsSmi_ptr_Eq, EqualElement_CheckIntPtrIsSmi_ptr_Eq,
    EqualElement_CheckJSDataViewBounds_ptr_Eq, EqualElement_CheckMaglevType_ptr_Eq,
    EqualElement_CheckMapsWithMigration_ptr_Eq, EqualElement_CheckMaps_ptr_Eq, EqualElement_CheckNotHole_ptr_Eq,
    EqualElement_CheckNotUndefined_ptr_Eq, EqualElement_CheckNumber_ptr_Eq, EqualElement_CheckSmi_ptr_Eq,
    EqualElement_CheckStringOrOddball_ptr_Eq, EqualElement_CheckString_ptr_Eq, EqualElement_CheckSymbol_ptr_Eq,
    EqualElement_CheckTypedArrayBounds_ptr_Eq, EqualElement_CheckTypedArrayValid_ptr_Eq,
    EqualElement_CheckUint32IsSmi_ptr_Eq, EqualElement_CheckValueEqualsInt32_ptr_Eq,
    EqualElement_CheckValueEqualsString_ptr_Eq, EqualElement_CheckValue_ptr_Eq,
    EqualElement_CheckedFloat64ToInt32_ptr_Eq, EqualElement_CheckedFloat64ToUint32_ptr_Eq,
    EqualElement_CheckedInt32ToUint32_ptr_Eq, EqualElement_CheckedIntPtrToInt32_ptr_Eq,
    EqualElement_CheckedIntPtrToUint32_ptr_Eq, EqualElement_CheckedInternalizedString_ptr_Eq,
    EqualElement_CheckedNumberToFloat64_ptr_Eq, EqualElement_CheckedNumberToInt32_ptr_Eq,
    EqualElement_CheckedObjectToIndex_ptr_Eq, EqualElement_CheckedSmiDecrement_ptr_Eq,
    EqualElement_CheckedSmiIncrement_ptr_Eq, EqualElement_CheckedSmiSizedInt32_ptr_Eq,
    EqualElement_CheckedSmiTagFloat64_ptr_Eq, EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
    EqualElement_CheckedSmiTagInt32_ptr_Eq, EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
    EqualElement_CheckedSmiTagUint32_ptr_Eq, EqualElement_CheckedSmiUntag_ptr_Eq,
    EqualElement_CheckedUint32ToInt32_ptr_Eq, EqualElement_CheckpointedJump_ptr_Eq, EqualElement_ConsStringMap_ptr_Eq,
    EqualElement_ConstantGapMove_ptr_Eq, EqualElement_ConstructForwardVarargs_ptr_Eq,
    EqualElement_ConstructWithSpread_ptr_Eq, EqualElement_Construct_ptr_Eq, EqualElement_ConvertHoleToUndefined_ptr_Eq,
    EqualElement_ConvertReceiver_ptr_Eq, EqualElement_CreateArrayLiteral_ptr_Eq, EqualElement_CreateClosure_ptr_Eq,
    EqualElement_CreateFastArrayElements_ptr_Eq, EqualElement_CreateFunctionContext_ptr_Eq,
    EqualElement_CreateObjectLiteral_ptr_Eq, EqualElement_CreateRegExpLiteral_ptr_Eq,
    EqualElement_CreateShallowArrayLiteral_ptr_Eq, EqualElement_DeadValue_ptr_Eq, EqualElement_Dead_ptr_Eq,
    EqualElement_DebugBreak_ptr_Eq, EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
    EqualElement_DefineNamedOwnGeneric_ptr_Eq, EqualElement_DeleteProperty_ptr_Eq, EqualElement_DeoptFrame_ptr_Eq,
    EqualElement_Deopt_ptr_Eq, EqualElement_FastCreateClosure_ptr_Eq, EqualElement_Float64Abs_ptr_Eq,
    EqualElement_Float64Add_ptr_Eq, EqualElement_Float64Compare_ptr_Eq, EqualElement_Float64Constant_ptr_Eq,
    EqualElement_Float64CountLeadingZeros_ptr_Eq, EqualElement_Float64Divide_ptr_Eq,
    EqualElement_Float64Exponentiate_ptr_Eq, EqualElement_Float64Ieee754Binary_ptr_Eq,
    EqualElement_Float64Ieee754Unary_ptr_Eq, EqualElement_Float64Max_ptr_Eq, EqualElement_Float64Min_ptr_Eq,
    EqualElement_Float64Modulus_ptr_Eq, EqualElement_Float64Multiply_ptr_Eq, EqualElement_Float64Negate_ptr_Eq,
    EqualElement_Float64RoundToFloat32_ptr_Eq, EqualElement_Float64Round_ptr_Eq, EqualElement_Float64SameValue_ptr_Eq,
    EqualElement_Float64SpeculateSafeAdd_ptr_Eq, EqualElement_Float64Sqrt_ptr_Eq, EqualElement_Float64Subtract_ptr_Eq,
    EqualElement_Float64ToBoolean_ptr_Eq, EqualElement_Float64ToSilencedFloat64_ptr_Eq,
    EqualElement_Float64ToString_ptr_Eq, EqualElement_Float64ToTagged_ptr_Eq,
    EqualElement_Float64ToUint8Clamped_ptr_Eq, EqualElement_ForInNext_ptr_Eq, EqualElement_ForInPrepare_ptr_Eq,
    EqualElement_FulfillPromise_ptr_Eq, EqualElement_FunctionEntryStackCheck_ptr_Eq, EqualElement_GapMove_ptr_Eq,
    EqualElement_GeneratorRestoreRegister_ptr_Eq, EqualElement_GeneratorStore_ptr_Eq, EqualElement_GenericAdd_ptr_Eq,
    EqualElement_GenericBitwiseAnd_ptr_Eq, EqualElement_GenericBitwiseNot_ptr_Eq, EqualElement_GenericBitwiseOr_ptr_Eq,
    EqualElement_GenericBitwiseXor_ptr_Eq, EqualElement_GenericDecrement_ptr_Eq, EqualElement_GenericDivide_ptr_Eq,
    EqualElement_GenericEqual_ptr_Eq, EqualElement_GenericExponentiate_ptr_Eq,
    EqualElement_GenericGreaterThanOrEqual_ptr_Eq, EqualElement_GenericGreaterThan_ptr_Eq,
    EqualElement_GenericIncrement_ptr_Eq, EqualElement_GenericLessThanOrEqual_ptr_Eq,
    EqualElement_GenericLessThan_ptr_Eq, EqualElement_GenericModulus_ptr_Eq, EqualElement_GenericMultiply_ptr_Eq,
    EqualElement_GenericNegate_ptr_Eq, EqualElement_GenericShiftLeft_ptr_Eq,
    EqualElement_GenericShiftRightLogical_ptr_Eq, EqualElement_GenericShiftRight_ptr_Eq,
    EqualElement_GenericStrictEqual_ptr_Eq, EqualElement_GenericSubtract_ptr_Eq, EqualElement_GetIterator_ptr_Eq,
    EqualElement_GetKeyedGeneric_ptr_Eq, EqualElement_GetSecondReturnedValue_ptr_Eq,
    EqualElement_GetTemplateObject_ptr_Eq, EqualElement_HasInPrototypeChain_ptr_Eq, EqualElement_HeapConstant_ptr_Eq,
    EqualElement_HoleyFloat64Constant_ptr_Eq, EqualElement_HoleyFloat64ToTagged_ptr_Eq, EqualElement_Identity_ptr_Eq,
    EqualElement_InitialValue_ptr_Eq, EqualElement_Int32AbsWithOverflow_ptr_Eq,
    EqualElement_Int32AddWithOverflow_ptr_Eq, EqualElement_Int32Add_ptr_Eq, EqualElement_Int32BitwiseAnd_ptr_Eq,
    EqualElement_Int32BitwiseNot_ptr_Eq, EqualElement_Int32BitwiseOr_ptr_Eq, EqualElement_Int32BitwiseXor_ptr_Eq,
    EqualElement_Int32Compare_ptr_Eq, EqualElement_Int32Constant_ptr_Eq, EqualElement_Int32CountLeadingZeros_ptr_Eq,
    EqualElement_Int32Decrement_ptr_Eq, EqualElement_Int32DivideWithOverflow_ptr_Eq, EqualElement_Int32Divide_ptr_Eq,
    EqualElement_Int32Increment_ptr_Eq, EqualElement_Int32ModulusWithOverflow_ptr_Eq,
    EqualElement_Int32MultiplyWithOverflow_ptr_Eq, EqualElement_Int32Multiply_ptr_Eq,
    EqualElement_Int32NegateWithOverflow_ptr_Eq, EqualElement_Int32ShiftLeft_ptr_Eq,
    EqualElement_Int32ShiftRightLogical_ptr_Eq, EqualElement_Int32ShiftRight_ptr_Eq,
    EqualElement_Int32SubtractWithOverflow_ptr_Eq, EqualElement_Int32Subtract_ptr_Eq,
    EqualElement_Int32ToBoolean_ptr_Eq, EqualElement_Int32ToNumber_ptr_Eq, EqualElement_Int32ToString_ptr_Eq,
    EqualElement_Int32ToUint8Clamped_ptr_Eq, EqualElement_IntPtrConstant_ptr_Eq, EqualElement_IntPtrToBoolean_ptr_Eq,
    EqualElement_IntPtrToNumber_ptr_Eq, EqualElement_Isolate_ptr_Eq, EqualElement_JumpLoop_ptr_Eq,
    EqualElement_Jump_ptr_Eq, EqualElement_LoadContextSlotNoCells_ptr_Eq, EqualElement_LoadContextSlot_ptr_Eq,
    EqualElement_LoadDataViewByteLength_ptr_Eq, EqualElement_LoadDataViewDataPointer_ptr_Eq,
    EqualElement_LoadDictionaryField_ptr_Eq, EqualElement_LoadDoubleDataViewElement_ptr_Eq,
    EqualElement_LoadEnumCacheLength_ptr_Eq, EqualElement_LoadFixedArrayElement_ptr_Eq,
    EqualElement_LoadFloat64_ptr_Eq, EqualElement_LoadGlobal_ptr_Eq, EqualElement_LoadInt32DataViewElement_ptr_Eq,
    EqualElement_LoadInt32_ptr_Eq, EqualElement_LoadNamedFromSuperGeneric_ptr_Eq, EqualElement_LoadNamedGeneric_ptr_Eq,
    EqualElement_LoadTypedArrayLength_ptr_Eq, EqualElement_LoadUint32DataViewElement_ptr_Eq,
    EqualElement_LogicalNot_ptr_Eq, EqualElement_MajorGCForCompilerTesting_ptr_Eq,
    EqualElement_MapPrototypeGetInt32Key_ptr_Eq, EqualElement_MapPrototypeGet_ptr_Eq,
    EqualElement_MaybeGrowFastElements_ptr_Eq, EqualElement_MemoryAddress_88ca, EqualElement_MigrateMapIfNeeded_ptr_Eq,
    EqualElement_MutablePage_ptr_Eq, EqualElement_NewConsString_ptr_Eq, EqualElement_NumberToString_ptr_Eq,
    EqualElement_ObjectField_equal_to_ObjectField, EqualElement_ObjectIsArray_ptr_Eq,
    EqualElement_OpIndex_equal_to_OpIndex, EqualElement_ProcessWasmArgument_ptr_Eq, EqualElement_RegisterInput_ptr_Eq,
    EqualElement_RestLength_ptr_Eq, EqualElement_Retain_ptr_Eq, EqualElement_Return_ptr_Eq,
    EqualElement_ReturnedValue_ptr_Eq, EqualElement_RootConstant_ptr_Eq, EqualElement_SetKeyedGeneric_ptr_Eq,
    EqualElement_SetNamedGeneric_ptr_Eq, EqualElement_SetPendingMessage_ptr_Eq, EqualElement_SetPrototypeHas_ptr_Eq,
    EqualElement_SmiConstant_ptr_Eq, EqualElement_SmiToString_ptr_Eq, EqualElement_StoreFixedDoubleArrayHole_ptr_Eq,
    EqualElement_StoreFloat64ContextCell_ptr_Eq, EqualElement_StoreFloat64_ptr_Eq, EqualElement_StoreGlobal_ptr_Eq,
    EqualElement_StoreInt32ContextCell_ptr_Eq, EqualElement_StoreInt32DataViewElement_ptr_Eq,
    EqualElement_StoreInt32_ptr_Eq, EqualElement_StoreIntTypedArrayElement_ptr_Eq, EqualElement_StoreMap_ptr_Eq,
    EqualElement_StoreSmiContextCell_ptr_Eq, EqualElement_StringAt_ptr_Eq, EqualElement_StringConcat_ptr_Eq,
    EqualElement_StringEqual_ptr_Eq, EqualElement_StringIndexOf_ptr_Eq, EqualElement_StringLength_ptr_Eq,
    EqualElement_StringLocaleCompareIntl_ptr_Eq, EqualElement_StringSlice_ptr_Eq, EqualElement_StringSubstring_ptr_Eq,
    EqualElement_Switch_ptr_Eq, EqualElement_TaggedCountLeadingZeros_ptr_Eq, EqualElement_TaggedEqual_ptr_Eq,
    EqualElement_TaggedIndexConstant_ptr_Eq, EqualElement_TaggedNotEqual_ptr_Eq,
    EqualElement_Tagged_HeapObject_KeyEqualSafe, EqualElement_TestInstanceOf_ptr_Eq, EqualElement_TestTypeOf_ptr_Eq,
    EqualElement_TestUndetectable_ptr_Eq, EqualElement_ThrowIfNotCallable_ptr_Eq, EqualElement_Throw_ptr_Eq,
    EqualElement_ToBooleanLogicalNot_ptr_Eq, EqualElement_ToBoolean_ptr_Eq, EqualElement_ToName_ptr_Eq,
    EqualElement_ToNumberOrNumeric_ptr_Eq, EqualElement_ToObject_ptr_Eq, EqualElement_ToString_ptr_Eq,
    EqualElement_TransitionElementsKind_ptr_Eq, EqualElement_Trap_ptr_Eq, EqualElement_TruncateFloat64ToInt32_ptr_Eq,
    EqualElement_TruncateUint32ToInt32_ptr_Eq, EqualElement_TrustedConstant_ptr_Eq,
    EqualElement_TurbofanStaticAssert_ptr_Eq, EqualElement_Uint32Constant_ptr_Eq, EqualElement_Uint32ToNumber_ptr_Eq,
    EqualElement_Uint32ToUint8Clamped_ptr_Eq, EqualElement_UnsafeFloat64ToInt32_ptr_Eq,
    EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq, EqualElement_UnsafeInt32ToUint32_ptr_Eq,
    EqualElement_UnsafeNumberToFloat64_ptr_Eq, EqualElement_UnsafeSmiTagFloat64_ptr_Eq,
    EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq, EqualElement_UnsafeSmiTagInt32_ptr_Eq,
    EqualElement_UnsafeSmiTagIntPtr_ptr_Eq, EqualElement_UnsafeSmiTagUint32_ptr_Eq, EqualElement_UnsafeSmiUntag_ptr_Eq,
    EqualElement_UnwrapStringWrapper_ptr_Eq, EqualElement_UpdateJSArrayLength_ptr_Eq,
    EqualElement_V_String__equal_to_V_String_, EqualElement_ValueNode_ptr_Eq, EqualElement_WasmCodePointer_3eea,
    EqualElement_WeakMapPrototypeGet_ptr_Eq, EqualElement_a0c4, EqualElement_a345, EqualElement_a6a6,
    EqualElement_ac3c, EqualElement_ad00, EqualElement_ad71, EqualElement_b282, EqualElement_b641, EqualElement_baf7,
    EqualElement_bb39, EqualElement_bd11, EqualElement_c4bc, EqualElement_c711, EqualElement_c788, EqualElement_caad,
    EqualElement_cbc5, EqualElement_ce5f, EqualElement_const_AllocateOp_ptr_Eq, EqualElement_const_AstRawString_ptr_Eq,
    EqualElement_const_BasicBlock_ptr_Eq, EqualElement_const_HeapObjectHeader_ptr_Eq,
    EqualElement_const_Instruction_ptr_Eq, EqualElement_const_NodeBase_ptr_Eq, EqualElement_const_i8_ptr_StringEq,
    EqualElement_d29e, EqualElement_d87d, EqualElement_dc20, EqualElement_dc96, EqualElement_e13a, EqualElement_e5e1,
    EqualElement_f41a, EqualElement_f5be, EqualElement_f956, EqualElement_i32_equal_to_i32, EqualElement_mutrtcvoid_Eq,
    EqualElement_pair_OpIndex_i32_c3a8, EqualElement_string_view_StringEq, EqualElement_u32_equal_to_u32,
    EqualElement_usize_equal_to_usize, HashElement_Hash_BlockIndex_1_0, HashElement_Hash_MemoryAddress_1_0,
    HashElement_Hash_ObjectField_1_0, HashElement_Hash_OpIndex_1_0, HashElement_Hash_V_String__1_0,
    HashElement_Hash_WasmCodePointer_1_0, HashElement_Hash_i32_1_0, HashElement_Hash_pair_OpIndex_i32_1_0,
    HashElement_Hash_u32_1_0, HashElement_Hash_usize_1_0, HashElement_Hasher_0_8, HashElement_StringHash_1_0,
    HashElement_hash_BasePage_ptr_0_8, HashElement_hash_MutablePage_ptr_0_8,
    container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
    container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
    container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
    container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e,
    container_internal_EqualElement_LoadTaggedField_ptr_Eq_ed3e2, container_internal_EqualElement_Phi_ptr_Eq_05d36,
    container_internal_EqualElement_Phi_ptr_Eq_94f16, container_internal_EqualElement_Phi_ptr_Eq_96889,
    container_internal_EqualElement_VirtualObject_ptr_Eq_28b24, container_internal_HashElement_Hash_1_0_07abe,
    container_internal_HashElement_Hash_1_0_136d6, container_internal_HashElement_Hash_1_0_15f9d,
    container_internal_HashElement_Hash_1_0_21181, container_internal_HashElement_Hash_1_0_241d2,
    container_internal_HashElement_Hash_1_0_457fd, container_internal_HashElement_Hash_1_0_56213,
    container_internal_HashElement_Hash_1_0_6a1ba, container_internal_HashElement_Hash_1_0_6c81c,
    container_internal_HashElement_Hash_1_0_951fb, container_internal_HashElement_Hash_1_0_952bd,
    container_internal_HashElement_Hash_1_0_a3f6a, container_internal_HashElement_Hash_1_0_baffa,
    container_internal_HashElement_Hash_1_0_bc3d7, container_internal_HashElement_Hash_1_0_edef3,
    container_internal_map_slot_policy_i32_GapMoveTargets_1c071,
    container_internal_map_slot_policy_i32_GapMoveTargets_3f687,
    container_internal_map_slot_policy_i32_GapMoveTargets_b4b47,
    container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    container_internal_map_slot_type_i32_GapMoveTargets_701de,
    container_internal_map_slot_type_i32_GapMoveTargets_d166b, map_slot_policy_3f1d, map_slot_policy_459b,
    map_slot_policy_73fc, map_slot_policy_7e43, map_slot_policy_BasePage_ptr_isize,
    map_slot_policy_BasicBlock_ptr_1a18, map_slot_policy_BasicBlock_ptr_BasicBlock_ptr,
    map_slot_policy_BasicBlock_ptr_MaybeSnapshot, map_slot_policy_BlockIndex_36d4, map_slot_policy_Block_ptr_BlockPhis,
    map_slot_policy_DeoptFrame_ptr_pair_Register_i32, map_slot_policy_Isolate_ptr_000a,
    map_slot_policy_Isolate_ptr_vector_PooledPage, map_slot_policy_MemoryAddress_dd47,
    map_slot_policy_MutablePage_ptr_9c86, map_slot_policy_NodeBase_ptr_Snapshot, map_slot_policy_ObjectField_Key,
    map_slot_policy_OpIndex_6225, map_slot_policy_OpIndex_BaseData, map_slot_policy_OpIndex_BlockIndex,
    map_slot_policy_OpIndex_Deduplicator_ptr, map_slot_policy_OpIndex_ZoneVector_OpIndex, map_slot_policy_OpIndex_dbe4,
    map_slot_policy_OpIndex_dde6, map_slot_policy_Phi_ptr_1dad, map_slot_policy_Phi_ptr_Phi_ptr,
    map_slot_policy_V_String__de47, map_slot_policy_ValueNode_ptr_BasicBlock_ptr,
    map_slot_policy_ValueNode_ptr_ValueNode_ptr, map_slot_policy_ValueNode_ptr_isize,
    map_slot_policy_WasmCodePointer_u32, map_slot_policy_a65a, map_slot_policy_ac5c, map_slot_policy_ca3e,
    map_slot_policy_cda9, map_slot_policy_cfa9, map_slot_policy_const_AllocateOp_ptr_u32,
    map_slot_policy_const_AstRawString_ptr_i32, map_slot_policy_const_NodeBase_ptr_NodeInfo, map_slot_policy_e601,
    map_slot_policy_i32_1556, map_slot_policy_i32_HeapEntry_ptr, map_slot_policy_pair_OpIndex_i32_1c4a,
    map_slot_policy_string_HeapEntry_ptr, map_slot_policy_u32_HeapEntry_ptr, map_slot_policy_u32_RegallocLoopInfo,
    map_slot_policy_u32_Snapshot, map_slot_policy_u32_u32, map_slot_policy_usize_Handle_HeapNumber, map_slot_type_1216,
    map_slot_type_2485, map_slot_type_4a2a, map_slot_type_8f8b, map_slot_type_97c2, map_slot_type_BasePage_ptr_isize,
    map_slot_type_BasicBlock_ptr_BasicBlock_ptr, map_slot_type_BasicBlock_ptr_MaybeSnapshot,
    map_slot_type_BasicBlock_ptr_f0bc, map_slot_type_BlockIndex_f6c8, map_slot_type_Block_ptr_BlockPhis,
    map_slot_type_DeoptFrame_ptr_pair_Register_i32, map_slot_type_Isolate_ptr_e1d7,
    map_slot_type_Isolate_ptr_vector_PooledPage, map_slot_type_MemoryAddress_ece3, map_slot_type_MutablePage_ptr_9767,
    map_slot_type_NodeBase_ptr_Snapshot, map_slot_type_ObjectField_Key, map_slot_type_OpIndex_10c9,
    map_slot_type_OpIndex_167a, map_slot_type_OpIndex_BaseData, map_slot_type_OpIndex_BlockIndex,
    map_slot_type_OpIndex_Deduplicator_ptr, map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_OpIndex_ca8e,
    map_slot_type_Phi_ptr_2336, map_slot_type_Phi_ptr_Phi_ptr, map_slot_type_V_String__7626,
    map_slot_type_ValueNode_ptr_BasicBlock_ptr, map_slot_type_ValueNode_ptr_ValueNode_ptr,
    map_slot_type_ValueNode_ptr_isize, map_slot_type_WasmCodePointer_u32, map_slot_type_a6d8, map_slot_type_c75d,
    map_slot_type_const_AllocateOp_ptr_u32, map_slot_type_const_AstRawString_ptr_i32,
    map_slot_type_const_NodeBase_ptr_NodeInfo, map_slot_type_d038, map_slot_type_ea21, map_slot_type_f3c9,
    map_slot_type_i32_HeapEntry_ptr, map_slot_type_i32_ec83, map_slot_type_pair_OpIndex_i32_36c9,
    map_slot_type_string_HeapEntry_ptr, map_slot_type_u32_HeapEntry_ptr, map_slot_type_u32_RegallocLoopInfo,
    map_slot_type_u32_Snapshot, map_slot_type_u32_u32, map_slot_type_usize_Handle_HeapNumber,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_10df, raw_hash_map_171c, raw_hash_map_2057, raw_hash_map_23c6, raw_hash_map_28b6, raw_hash_map_29b4,
    raw_hash_map_2dff, raw_hash_map_34be, raw_hash_map_3545, raw_hash_map_408a, raw_hash_map_423c, raw_hash_map_53b4,
    raw_hash_map_5dd3, raw_hash_map_643d, raw_hash_map_6ad4, raw_hash_map_6d01, raw_hash_map_6d5e, raw_hash_map_75d1,
    raw_hash_map_764c, raw_hash_map_7950, raw_hash_map_7b28, raw_hash_map_7ff4, raw_hash_map_81ac, raw_hash_map_869e,
    raw_hash_map_8a4b, raw_hash_map_9039, raw_hash_map_94c3, raw_hash_map_9532, raw_hash_map_9595, raw_hash_map_9858,
    raw_hash_map_991b, raw_hash_map_FlatHashMapPolicy_u32_Snapshot, raw_hash_map_a06e, raw_hash_map_a29d,
    raw_hash_map_a461, raw_hash_map_a4d1, raw_hash_map_b25f, raw_hash_map_b5e4, raw_hash_map_be86, raw_hash_map_c881,
    raw_hash_map_cab4, raw_hash_map_cd73, raw_hash_map_d2b8, raw_hash_map_d3fc, raw_hash_map_d8b2, raw_hash_map_dcfe,
    raw_hash_map_e356, raw_hash_map_e44a, raw_hash_map_e56d, raw_hash_map_e786, raw_hash_map_f21a, raw_hash_map_f846,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_026a_EmplaceDecomposable, raw_hash_set_1302_EmplaceDecomposable,
    raw_hash_set_1ad9_EmplaceDecomposable, raw_hash_set_1bc9_EmplaceDecomposable,
    raw_hash_set_2e8c_EmplaceDecomposable, raw_hash_set_3816_EmplaceDecomposable,
    raw_hash_set_3842_EmplaceDecomposable, raw_hash_set_4d9d_EmplaceDecomposable,
    raw_hash_set_5e65_EmplaceDecomposable, raw_hash_set_6103_EmplaceDecomposable,
    raw_hash_set_66dd_EmplaceDecomposable, raw_hash_set_6822_EmplaceDecomposable,
    raw_hash_set_687d_EmplaceDecomposable, raw_hash_set_6dd8_EmplaceDecomposable,
    raw_hash_set_78a6_EmplaceDecomposable, raw_hash_set_795e_EmplaceDecomposable,
    raw_hash_set_84ce_EmplaceDecomposable, raw_hash_set_872d_EmplaceDecomposable,
    raw_hash_set_8904_EmplaceDecomposable, raw_hash_set_89de_EmplaceDecomposable,
    raw_hash_set_8a71_EmplaceDecomposable, raw_hash_set_8d60_EmplaceDecomposable,
    raw_hash_set_8f82_EmplaceDecomposable, raw_hash_set_FlatHashMapPolicy_u32_Snapshot_EmplaceDecomposable,
    raw_hash_set_acbb_EmplaceDecomposable, raw_hash_set_b329_EmplaceDecomposable,
    raw_hash_set_c8d2_EmplaceDecomposable, raw_hash_set_cc36_EmplaceDecomposable,
    raw_hash_set_f401_EmplaceDecomposable, raw_hash_set_f65d_EmplaceDecomposable,
    raw_hash_set_fabf_EmplaceDecomposable,
};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{
    Hash_BlockIndex, Hash_MemoryAddress, Hash_ObjectField, Hash_OpIndex, Hash_V_String_, Hash_pair_OpIndex_i32,
    Hash_u32,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_HeapNumber;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_Register_0_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_2b35, ZoneAllocator_3338, ZoneAllocator_3628,
    ZoneAllocator_3672, ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_5449, ZoneAllocator_5e4d,
    ZoneAllocator_6244, ZoneAllocator_6557, ZoneAllocator_6e76, ZoneAllocator_7189, ZoneAllocator_7e77,
    ZoneAllocator_9377, ZoneAllocator_93c7, ZoneAllocator_941c, ZoneAllocator_9cbb, ZoneAllocator_de54,
    ZoneAllocator_e75c, ZoneAllocator_eebc, ZoneAllocator_f68d, ZoneAllocator_i8,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32, ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis, ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
    ZoneAllocator_pair_const_ObjectField_Key, ZoneAllocator_pair_const_OpIndex_BlockIndex,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr, ZoneAllocator_pair_const_ValueNode_ptr_isize,
    ZoneAllocator_pair_const_u32_u32, internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
use crate::src::zone::zone_containers::{ZoneVector_OpIndex, ZoneVector_pair_Phi_ptr_Key};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_BasicBlock_ptr_Eq, HashEq_BasicBlock_ptr_Hash, HashEq_Block_ptr_Eq, HashEq_Block_ptr_Hash,
    HashEq_DeoptFrame_ptr_Eq, HashEq_DeoptFrame_ptr_Hash, HashEq_InlinedAllocation_ptr_Eq,
    HashEq_InlinedAllocation_ptr_Hash, HashEq_LoadTaggedField_ptr_Eq, HashEq_LoadTaggedField_ptr_Hash,
    HashEq_NodeBase_ptr_Eq, HashEq_NodeBase_ptr_Hash, HashEq_Phi_ptr_Eq, HashEq_Phi_ptr_Hash, HashEq_ValueNode_ptr_Eq,
    HashEq_ValueNode_ptr_Hash, HashEq_const_AllocateOp_ptr_Eq, HashEq_const_AllocateOp_ptr_Hash,
    HashEq_const_AstRawString_ptr_Eq, HashEq_const_AstRawString_ptr_Hash, HashEq_const_BasicBlock_ptr_Eq,
    HashEq_const_BasicBlock_ptr_Hash, HashEq_const_Instruction_ptr_Eq, HashEq_const_Instruction_ptr_Hash,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash_i32;

// -----------------------------------------------------------------------------
// absl::flat_hash_map
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container which
// has been optimized for both speed and memory footprint in most common use
// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
// the following notable differences:
//
// * Requires keys that are CopyConstructible
// * Requires values that are MoveConstructible
// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
//   `insert()`, provided that the map is provided a compatible heterogeneous
//   hashing function and equality operator. See below for details.
// * Invalidates any references and pointers to elements within the table after
//   `rehash()` and when the table is moved.
// * Contains a `capacity()` member function indicating the number of element
//   slots (open, deleted, and empty) within the hash map.
// * Returns `void` from the `erase(iterator)` overload.
// * Constructors accept reservation size as an optional argument instead of
//   bucket count. Reservation size is the number of elements that fits in the
//   map before rehash.
// * insert/emplace and other modification functions return special iterator
//   that doesn't support iteration. std::next(it) for such iterators would
//   always point to the end().
//
// TODO(b/519468416): copy redacted version of notable differences to
// node_hash_* files.
//
// By default, `flat_hash_map` uses the `absl::Hash` hashing framework.
// All fundamental and Abseil types that support the `absl::Hash` framework have
// a compatible equality operator for comparing insertions into `flat_hash_map`.
// If your type is not yet supported by the `absl::Hash` framework, see
// absl/hash/hash.h for information on extending Abseil hashing to user-defined
// types.
//
// Using `absl::flat_hash_map` at interface boundaries in dynamically loaded
// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
// be randomized across dynamically loaded libraries.
//
// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
// parameters can be used or `T` should have public inner types
// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
// well-formed. Both types are basically functors:
// * `Hash` should support `size_t operator()(U val) const` that returns a hash
// for the given `val`.
// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
// if `lhs` is equal to `rhs`.
//
// In most cases `T` needs only to provide the `absl_container_hash`. In this
// case `std::equal_to<void>` will be used instead of `eq` part.
//
// NOTE: A `flat_hash_map` stores its value types directly inside its
// implementation array to avoid memory indirection. Because a `flat_hash_map`
// is designed to move data when rehashed, map values will not retain pointer
// stability. If you require pointer stability, or if your values are large,
// consider using `absl::flat_hash_map<Key, std::unique_ptr<Value>>` instead.
// If your types are not moveable or you require pointer stability for keys,
// consider `absl::node_hash_map`.
//
// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
//  * Iteration takes O(capacity) time, not O(size).
//  * erase() slows down begin() and ++iterator.
//  * Capacity only shrinks on rehash() or clear() -- not on erase().
//
// Example:
//
//   // Create a flat hash map of three strings (that map to strings)
//   absl::flat_hash_map<std::string, std::string> ducks =
//     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
//
//   // Insert a new element into the flat hash map
//   ducks.insert({"d", "donald"});
//
//   // Force a rehash of the flat hash map
//   ducks.rehash(0);
//
//   // Find the element with the key "b"
//   std::string search_key = "b";
//   auto result = ducks.find(search_key);
//   if (result != ducks.end()) {
//     std::cout << "Result: " << result->second << std::endl;
//   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_0d1d {
    pub base: raw_hash_map_a29d,
}

impl flat_hash_map_0d1d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_a29d::dtor(this as *mut raw_hash_map_a29d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_9789 {
    pub base: raw_hash_map_a4d1,
}

impl flat_hash_map_9789 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_a4d1::dtor(this as *mut raw_hash_map_a4d1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_e2cb {
    pub base: raw_hash_map_869e,
}

impl flat_hash_map_e2cb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_869e::dtor(this as *mut raw_hash_map_869e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_b442 {
    pub base: raw_hash_map_8a4b,
}

impl flat_hash_map_b442 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_const_AstRawString_ptr_Hash,
        p3: HashEq_const_AstRawString_ptr_Eq,
        p4: ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ) {
        raw_hash_map_8a4b::ctor(this as *mut raw_hash_map_8a4b, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_8a4b::dtor(this as *mut raw_hash_map_8a4b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_dae9 {
    pub base: raw_hash_map_9595,
}

impl flat_hash_map_dae9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_const_Instruction_ptr_Hash,
        p3: HashEq_const_Instruction_ptr_Eq,
        p4: ZoneAllocator_3628,
    ) {
        raw_hash_map_9595::ctor(this as *mut raw_hash_map_9595, p1, p2, p3, p4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_229e {
    pub base: raw_hash_map_423c,
}

impl flat_hash_map_229e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_const_AllocateOp_ptr_Hash,
        p3: HashEq_const_AllocateOp_ptr_Eq,
        p4: ZoneAllocator_6e76,
    ) {
        raw_hash_map_423c::ctor(this as *mut raw_hash_map_423c, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_423c::dtor(this as *mut raw_hash_map_423c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_632d {
    pub base: raw_hash_map_a461,
}

impl flat_hash_map_632d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_const_AllocateOp_ptr_Hash,
        p3: HashEq_const_AllocateOp_ptr_Eq,
        p4: ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    ) {
        raw_hash_map_a461::ctor(this as *mut raw_hash_map_a461, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_a461::dtor(this as *mut raw_hash_map_a461); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_c592 {
    pub base: raw_hash_map_6d01,
}

impl flat_hash_map_c592 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_const_BasicBlock_ptr_Hash,
        p3: HashEq_const_BasicBlock_ptr_Eq,
        p4: ZoneAllocator_4cc7,
    ) {
        raw_hash_map_6d01::ctor(this as *mut raw_hash_map_6d01, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_6d01::dtor(this as *mut raw_hash_map_6d01); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_0540 {
    pub base: raw_hash_map_75d1,
}

impl flat_hash_map_0540 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_75d1::dtor(this as *mut raw_hash_map_75d1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_BasePage_ptr_6c47 {
    pub base: raw_hash_map_d2b8,
}

impl rt::Destroy for flat_hash_map_BasePage_ptr_6c47 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_BasePage_ptr_6c47) { flat_hash_map_BasePage_ptr_6c47::dtor(this) }
}

impl flat_hash_map_BasePage_ptr_6c47 {
    #[inline]
    pub unsafe fn new_flat_hash_map_BasePage_ptr_6c47_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_map_d2b8::new_raw_hash_map_d2b8_ref(p1 as *mut raw_hash_map_d2b8) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_d2b8::dtor(this as *mut raw_hash_map_d2b8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_e38b {
    pub base: raw_hash_map_cab4,
}

impl flat_hash_map_i32_e38b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_i32, p3: equal_to_i32, p4: ZoneAllocator_7e77) {
        raw_hash_map_cab4::ctor(this as *mut raw_hash_map_cab4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_cab4::dtor(this as *mut raw_hash_map_cab4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_d8ae {
    pub base: raw_hash_map_34be,
}

impl flat_hash_map_i32_d8ae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_34be::dtor(this as *mut raw_hash_map_34be); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_c486 {
    pub base: raw_hash_map_28b6,
}

impl flat_hash_map_i32_c486 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_28b6::dtor(this as *mut raw_hash_map_28b6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_cb71 {
    pub base: raw_hash_map_643d,
}

impl flat_hash_map_i32_cb71 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_643d::dtor(this as *mut raw_hash_map_643d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_i32_5357 {
    pub base: raw_hash_map_764c,
}

impl flat_hash_map_i32_5357 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_764c::dtor(this as *mut raw_hash_map_764c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_pair_OpIndex_i32_3535 {
    pub base: raw_hash_map_e356,
}

impl flat_hash_map_pair_OpIndex_i32_3535 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_pair_OpIndex_i32,
        p3: equal_to_pair_OpIndex_i32,
        p4: ZoneAllocator_6557,
    ) {
        raw_hash_map_e356::ctor(this as *mut raw_hash_map_e356, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_e356::dtor(this as *mut raw_hash_map_e356); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_string_8493 {
    pub base: raw_hash_map_e786,
}

impl flat_hash_map_string_8493 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_e786::dtor(this as *mut raw_hash_map_e786); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_u32_u32_Hash_u32_a691 {
    pub base: raw_hash_map_171c,
}

impl flat_hash_map_u32_u32_Hash_u32_a691 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_u32,
        p3: equal_to_u32,
        p4: ZoneAllocator_pair_const_u32_u32,
    ) {
        raw_hash_map_171c::ctor(this as *mut raw_hash_map_171c, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_171c::dtor(this as *mut raw_hash_map_171c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_u32_6e5c {
    pub base: raw_hash_map_be86,
}

impl flat_hash_map_u32_6e5c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_be86::dtor(this as *mut raw_hash_map_be86); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_u32_Snapshot_9bbc {
    pub base: raw_hash_map_FlatHashMapPolicy_u32_Snapshot,
}

impl flat_hash_map_u32_Snapshot_9bbc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_map_FlatHashMapPolicy_u32_Snapshot::dtor(this as *mut raw_hash_map_FlatHashMapPolicy_u32_Snapshot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_u32_2581 {
    pub base: raw_hash_map_f21a,
}

impl flat_hash_map_u32_2581 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_f21a::dtor(this as *mut raw_hash_map_f21a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_usize_46d1 {
    pub base: raw_hash_map_a06e,
}

impl rt::Destroy for flat_hash_map_usize_46d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_usize_46d1) { flat_hash_map_usize_46d1::dtor(this) }
}

impl flat_hash_map_usize_46d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_a06e::dtor(this as *mut raw_hash_map_a06e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Isolate_ptr_8510 {
    pub base: raw_hash_map_e56d,
}

impl rt::Destroy for flat_hash_map_Isolate_ptr_8510 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_Isolate_ptr_8510) { flat_hash_map_Isolate_ptr_8510::dtor(this) }
}

impl flat_hash_map_Isolate_ptr_8510 {
    #[inline]
    pub unsafe fn new_flat_hash_map_Isolate_ptr_8510_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_map_e56d::new_raw_hash_map_e56d_ref(p1 as *mut raw_hash_map_e56d) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_e56d::op_assign(this as *mut raw_hash_map_e56d, p1 as *mut raw_hash_map_e56d);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_e56d::dtor(this as *mut raw_hash_map_e56d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Isolate_ptr_9a48 {
    pub base: raw_hash_map_94c3,
}

impl rt::Destroy for flat_hash_map_Isolate_ptr_9a48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_Isolate_ptr_9a48) { flat_hash_map_Isolate_ptr_9a48::dtor(this) }
}

impl flat_hash_map_Isolate_ptr_9a48 {
    #[inline]
    pub unsafe fn new_flat_hash_map_Isolate_ptr_9a48_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_map_94c3::new_raw_hash_map_94c3_ref(p1 as *mut raw_hash_map_94c3) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_94c3::op_assign(this as *mut raw_hash_map_94c3, p1 as *mut raw_hash_map_94c3);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_94c3::dtor(this as *mut raw_hash_map_94c3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_MutablePage_ptr_70d8 {
    pub base: raw_hash_map_10df,
}

impl flat_hash_map_MutablePage_ptr_70d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_10df::dtor(this as *mut raw_hash_map_10df); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_3705 {
    pub base: raw_hash_map_d8b2,
}

impl flat_hash_map_3705 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_d8b2::dtor(this as *mut raw_hash_map_d8b2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_WasmCodePointer_5673 {
    pub base: raw_hash_map_991b,
}

impl rt::Destroy for flat_hash_map_WasmCodePointer_5673 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_WasmCodePointer_5673) { flat_hash_map_WasmCodePointer_5673::dtor(this) }
}

impl flat_hash_map_WasmCodePointer_5673 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_991b::dtor(this as *mut raw_hash_map_991b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Block_ptr_98ca {
    pub base: raw_hash_map_dcfe,
}

impl flat_hash_map_Block_ptr_98ca {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Block_ptr_Hash,
        p3: HashEq_Block_ptr_Eq,
        p4: ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ) {
        raw_hash_map_dcfe::ctor(this as *mut raw_hash_map_dcfe, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_dcfe::dtor(this as *mut raw_hash_map_dcfe); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_BlockIndex_caf5 {
    pub base: raw_hash_map_b5e4,
}

impl flat_hash_map_BlockIndex_caf5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_BlockIndex,
        p3: equal_to_BlockIndex,
        p4: ZoneAllocator_2b35,
    ) {
        raw_hash_map_b5e4::ctor(this as *mut raw_hash_map_b5e4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_b5e4::dtor(this as *mut raw_hash_map_b5e4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_MemoryAddress_764a {
    pub base: raw_hash_map_53b4,
}

impl flat_hash_map_MemoryAddress_764a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_MemoryAddress,
        p3: equal_to_MemoryAddress,
        p4: ZoneAllocator_93c7,
    ) {
        raw_hash_map_53b4::ctor(this as *mut raw_hash_map_53b4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_53b4::dtor(this as *mut raw_hash_map_53b4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_d7c2 {
    pub base: raw_hash_map_7ff4,
}

impl flat_hash_map_OpIndex_d7c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_OpIndex, p3: equal_to_OpIndex, p4: ZoneAllocator_9377) {
        raw_hash_map_7ff4::ctor(this as *mut raw_hash_map_7ff4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_7ff4::dtor(this as *mut raw_hash_map_7ff4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_BaseData_bb73 {
    pub base: raw_hash_map_5dd3,
}

impl flat_hash_map_OpIndex_BaseData_bb73 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_OpIndex,
        p3: equal_to_OpIndex,
        p4: internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    ) {
        raw_hash_map_5dd3::ctor(this as *mut raw_hash_map_5dd3, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_5dd3::dtor(this as *mut raw_hash_map_5dd3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_a3fc {
    pub base: raw_hash_map_6d5e,
}

impl flat_hash_map_OpIndex_a3fc {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self { Self { base: raw_hash_map_6d5e::new(p1 as *mut raw_hash_map_6d5e) } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_6d5e::op_assign(this as *mut raw_hash_map_6d5e, p1 as *mut raw_hash_map_6d5e);
        this
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_OpIndex,
        p3: equal_to_OpIndex,
        p4: ZoneAllocator_pair_const_OpIndex_BlockIndex,
    ) {
        raw_hash_map_6d5e::ctor(this as *mut raw_hash_map_6d5e, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_6d5e::dtor(this as *mut raw_hash_map_6d5e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_47ff {
    pub base: raw_hash_map_6ad4,
}

impl flat_hash_map_OpIndex_47ff {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_OpIndex, p3: equal_to_OpIndex, p4: ZoneAllocator_5e4d) {
        raw_hash_map_6ad4::ctor(this as *mut raw_hash_map_6ad4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_6ad4::dtor(this as *mut raw_hash_map_6ad4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_d45b {
    pub base: raw_hash_map_e44a,
}

impl flat_hash_map_OpIndex_d45b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_OpIndex, p3: equal_to_OpIndex, p4: ZoneAllocator_9cbb) {
        raw_hash_map_e44a::ctor(this as *mut raw_hash_map_e44a, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_e44a::dtor(this as *mut raw_hash_map_e44a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_e394 {
    pub base: raw_hash_map_23c6,
}

impl flat_hash_map_OpIndex_e394 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_OpIndex, p3: equal_to_OpIndex, p4: ZoneAllocator_6244) {
        raw_hash_map_23c6::ctor(this as *mut raw_hash_map_23c6, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_23c6::dtor(this as *mut raw_hash_map_23c6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_OpIndex_d12c {
    pub base: raw_hash_map_3545,
}

impl flat_hash_map_OpIndex_d12c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_OpIndex, p3: equal_to_OpIndex, p4: ZoneAllocator_3338) {
        raw_hash_map_3545::ctor(this as *mut raw_hash_map_3545, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_3545::dtor(this as *mut raw_hash_map_3545); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_V_String__0b86 {
    pub base: raw_hash_map_f846,
}

impl flat_hash_map_V_String__0b86 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: usize, p2: Hash_V_String_, p3: equal_to_V_String_, p4: ZoneAllocator_e75c) {
        raw_hash_map_f846::ctor(this as *mut raw_hash_map_f846, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_f846::dtor(this as *mut raw_hash_map_f846); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_BasicBlock_ptr_3096 {
    pub base: raw_hash_map_7950,
}

impl flat_hash_map_BasicBlock_ptr_3096 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_BasicBlock_ptr_Hash,
        p3: HashEq_BasicBlock_ptr_Eq,
        p4: ZoneAllocator_7189,
    ) {
        raw_hash_map_7950::ctor(this as *mut raw_hash_map_7950, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_7950::dtor(this as *mut raw_hash_map_7950); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_BasicBlock_ptr_bd10 {
    pub base: raw_hash_map_c881,
}

impl flat_hash_map_BasicBlock_ptr_bd10 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_BasicBlock_ptr_Hash,
        p3: HashEq_BasicBlock_ptr_Eq,
        p4: ZoneAllocator_941c,
    ) {
        raw_hash_map_c881::ctor(this as *mut raw_hash_map_c881, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_c881::dtor(this as *mut raw_hash_map_c881); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_BasicBlock_ptr_7442 {
    pub base: raw_hash_map_9858,
}

impl flat_hash_map_BasicBlock_ptr_7442 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_BasicBlock_ptr_Hash,
        p3: HashEq_BasicBlock_ptr_Eq,
        p4: ZoneAllocator_5449,
    ) {
        raw_hash_map_9858::ctor(this as *mut raw_hash_map_9858, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_9858::dtor(this as *mut raw_hash_map_9858); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_DeoptFrame_ptr_79aa {
    pub base: raw_hash_map_cd73,
}

impl flat_hash_map_DeoptFrame_ptr_79aa {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_DeoptFrame_ptr_Hash,
        p3: HashEq_DeoptFrame_ptr_Eq,
        p4: ZoneAllocator_de54,
    ) {
        raw_hash_map_cd73::ctor(this as *mut raw_hash_map_cd73, p1, p2, p3, p4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_8427 {
    pub base: raw_hash_map_2dff,
}

impl flat_hash_map_8427 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_InlinedAllocation_ptr_Hash,
        p3: HashEq_InlinedAllocation_ptr_Eq,
        p4: ZoneAllocator_eebc,
    ) {
        raw_hash_map_2dff::ctor(this as *mut raw_hash_map_2dff, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_2dff::dtor(this as *mut raw_hash_map_2dff); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_b0d9 {
    pub base: raw_hash_map_7b28,
}

impl flat_hash_map_b0d9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_InlinedAllocation_ptr_Hash,
        p3: HashEq_InlinedAllocation_ptr_Eq,
        p4: ZoneAllocator_1b93,
    ) {
        raw_hash_map_7b28::ctor(this as *mut raw_hash_map_7b28, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_7b28::dtor(this as *mut raw_hash_map_7b28); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_d656 {
    pub base: raw_hash_map_29b4,
}

impl flat_hash_map_d656 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_LoadTaggedField_ptr_Hash,
        p3: HashEq_LoadTaggedField_ptr_Eq,
        p4: ZoneAllocator_2516,
    ) {
        raw_hash_map_29b4::ctor(this as *mut raw_hash_map_29b4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_29b4::dtor(this as *mut raw_hash_map_29b4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_NodeBase_ptr_c67a {
    pub base: raw_hash_map_81ac,
}

impl flat_hash_map_NodeBase_ptr_c67a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_NodeBase_ptr_Hash,
        p3: HashEq_NodeBase_ptr_Eq,
        p4: ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
    ) {
        raw_hash_map_81ac::ctor(this as *mut raw_hash_map_81ac, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_81ac::dtor(this as *mut raw_hash_map_81ac); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_ObjectField_Key_4806 {
    pub base: raw_hash_map_9532,
}

impl flat_hash_map_ObjectField_Key_4806 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: Hash_ObjectField,
        p3: equal_to_ObjectField,
        p4: ZoneAllocator_pair_const_ObjectField_Key,
    ) {
        raw_hash_map_9532::ctor(this as *mut raw_hash_map_9532, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_9532::dtor(this as *mut raw_hash_map_9532); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Phi_ptr_9637 {
    pub base: raw_hash_map_408a,
}

impl flat_hash_map_Phi_ptr_9637 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Phi_ptr_Hash,
        p3: HashEq_Phi_ptr_Eq,
        p4: ZoneAllocator_f68d,
    ) {
        raw_hash_map_408a::ctor(this as *mut raw_hash_map_408a, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_408a::dtor(this as *mut raw_hash_map_408a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_Phi_ptr_Phi_ptr_3a72 {
    pub base: raw_hash_map_9039,
}

impl flat_hash_map_Phi_ptr_Phi_ptr_3a72 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Phi_ptr_Hash,
        p3: HashEq_Phi_ptr_Eq,
        p4: ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ) {
        raw_hash_map_9039::ctor(this as *mut raw_hash_map_9039, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_9039::dtor(this as *mut raw_hash_map_9039); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_ValueNode_ptr_810b {
    pub base: raw_hash_map_2057,
}

impl flat_hash_map_ValueNode_ptr_810b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_ValueNode_ptr_Hash,
        p3: HashEq_ValueNode_ptr_Eq,
        p4: ZoneAllocator_pair_const_ValueNode_ptr_isize,
    ) {
        raw_hash_map_2057::ctor(this as *mut raw_hash_map_2057, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_2057::dtor(this as *mut raw_hash_map_2057); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_ValueNode_ptr_06ad {
    pub base: raw_hash_map_b25f,
}

impl flat_hash_map_ValueNode_ptr_06ad {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_ValueNode_ptr_Hash,
        p3: HashEq_ValueNode_ptr_Eq,
        p4: ZoneAllocator_40c4,
    ) {
        raw_hash_map_b25f::ctor(this as *mut raw_hash_map_b25f, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_b25f::dtor(this as *mut raw_hash_map_b25f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map_ValueNode_ptr_797e {
    pub base: raw_hash_map_d3fc,
}

impl flat_hash_map_ValueNode_ptr_797e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_ValueNode_ptr_Hash,
        p3: HashEq_ValueNode_ptr_Eq,
        p4: ZoneAllocator_3672,
    ) {
        raw_hash_map_d3fc::ctor(this as *mut raw_hash_map_d3fc, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { raw_hash_map_d3fc::dtor(this as *mut raw_hash_map_d3fc); }
}

impl flat_hash_map_0d1d {
    // Constructors and Assignment Operators
    //
    // A flat_hash_map supports the same overload set as `std::unordered_map`
    // for construction and assignment:
    //
    // *  Default constructor
    //
    //    // No allocation for the table's elements is made.
    //    absl::flat_hash_map<int, std::string> map1;
    //
    // * Initializer List constructor
    //
    //   absl::flat_hash_map<int, std::string> map2 =
    //       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    //
    // * Copy constructor
    //
    //   absl::flat_hash_map<int, std::string> map3(map2);
    //
    // * Copy assignment operator
    //
    //   // Hash functor and Comparator are copied as well
    //   absl::flat_hash_map<int, std::string> map4;
    //   map4 = map3;
    //
    // * Move constructor
    //
    //   // Move is guaranteed efficient
    //   absl::flat_hash_map<int, std::string> map5(std::move(map4));
    //
    //   // After the move, map4 is in a valid but unspecified state. The only
    //   // operations guaranteed to be safe on a moved-from map are destruction,
    //   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    //   // iteration) results in undefined behavior.
    //
    // * Move assignment operator
    //
    //   // May be efficient if allocators are compatible
    //   absl::flat_hash_map<int, std::string> map6;
    //   map6 = std::move(map5);
    //
    //   // Same moved-from guarantees apply to map5 after this operation.
    //
    // * Range constructor
    //
    //   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    //   absl::flat_hash_map<int, std::string> map7(v.begin(), v.end());
    //
    // * from_range constructor (C++23)
    //
    //   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    //   absl::flat_hash_map<int, std::string> map8(std::from_range, v);
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_a29d::new() } }
}

impl flat_hash_map_9789 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_a4d1::new() } }
}

impl flat_hash_map_e2cb {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_869e::new() } }
}

impl flat_hash_map_0540 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_75d1::new() } }
}

impl flat_hash_map_BasePage_ptr_6c47 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_d2b8::new() } }
}

impl flat_hash_map_i32_d8ae {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_34be::new() } }
}

impl flat_hash_map_i32_c486 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_28b6::new() } }
}

impl flat_hash_map_i32_cb71 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_643d::new() } }
}

impl flat_hash_map_i32_5357 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_764c::new() } }
}

impl flat_hash_map_string_8493 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_e786::new() } }
}

impl flat_hash_map_u32_6e5c {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_be86::new() } }
}

impl flat_hash_map_u32_Snapshot_9bbc {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_FlatHashMapPolicy_u32_Snapshot::new() } }
}

impl flat_hash_map_u32_2581 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_f21a::new() } }
}

impl flat_hash_map_usize_46d1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_a06e::new() } }
}

impl flat_hash_map_Isolate_ptr_8510 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_e56d::new() } }
}

impl flat_hash_map_Isolate_ptr_9a48 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_94c3::new() } }
}

impl flat_hash_map_MutablePage_ptr_70d8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_10df::new() } }
}

impl flat_hash_map_3705 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_d8b2::new() } }
}

impl flat_hash_map_WasmCodePointer_5673 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_map_991b::new() } }
}

// These members are common to all template instantiations, so we factor them
// out into this base class to avoid re-instantiating similar templates multiple
// times, reducing compilation time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicyBase {
    pub _empty: u8,
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply_1879(
        f: *mut EqualElement_const_i8_ptr_StringEq,
        args: *mut pair_const_string_HeapEntry_ptr,
    ) -> bool {
        DecomposePair_088f(f, args)
    }

    #[inline]
    pub unsafe fn apply_4858(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, args: *mut pair_b2d4) -> bool {
        DecomposePair_248d(f, args)
    }

    #[inline]
    pub unsafe fn apply_9c27(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, args: *mut pair_1880) -> bool {
        DecomposePair_1f94(f, args)
    }

    #[inline]
    pub unsafe fn apply_3bcd(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, args: *mut pair_e08c) -> bool {
        DecomposePair_0021(f, args)
    }

    #[inline]
    pub unsafe fn apply_894c(
        f: *mut EqualElement_const_AstRawString_ptr_Eq,
        args: *mut __Cr_pair_const_AstRawString_ptr_i32_f9723,
    ) -> bool {
        DecomposePair_975f(f, args)
    }

    #[inline]
    pub unsafe fn apply_eff2(f: *mut EqualElement_const_Instruction_ptr_Eq, args: *mut pair_895c) -> bool {
        DecomposePair_9a47(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa90(f: *mut EqualElement_const_AllocateOp_ptr_Eq, args: *mut pair_48b0) -> bool {
        DecomposePair_f1cb(f, args)
    }

    #[inline]
    pub unsafe fn apply_3eaa(
        f: *mut EqualElement_const_AllocateOp_ptr_Eq,
        args: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b,
    ) -> bool {
        DecomposePair_8723(f, args)
    }

    #[inline]
    pub unsafe fn apply_12bb(f: *mut EqualElement_const_BasicBlock_ptr_Eq, args: *mut pair_3fd4) -> bool {
        DecomposePair_380e(f, args)
    }

    #[inline]
    pub unsafe fn apply_dd88(
        f: *mut EqualElement_const_NodeBase_ptr_Eq,
        args: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
    ) -> bool {
        DecomposePair_b85d(f, args)
    }

    #[inline]
    pub unsafe fn apply_db61(f: *mut EqualElement_BasePage_ptr_Eq, args: *mut pair_const_BasePage_ptr_isize) -> bool {
        DecomposePair_3052(f, args)
    }

    #[inline]
    pub unsafe fn apply_277a(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
        args: *mut pair_1880,
    ) -> bool {
        DecomposePair_4f64(f, args)
    }

    #[inline]
    pub unsafe fn apply_02fb(f: *mut EqualElement_i32_equal_to_i32, args: *mut pair_const_i32_9ae8) -> bool {
        DecomposePair_4f30(f, args)
    }

    #[inline]
    pub unsafe fn apply_4bcb(f: *mut EqualElement_i32_equal_to_i32, args: *mut pair_const_i32_HeapEntry_ptr) -> bool {
        DecomposePair_e530(f, args)
    }

    #[inline]
    pub unsafe fn apply_f40a(
        f: *mut EqualElement_i32_equal_to_i32,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> bool {
        DecomposePair_c472(f, args)
    }

    #[inline]
    pub unsafe fn apply_894d(
        f: *mut EqualElement_i32_equal_to_i32,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> bool {
        DecomposePair_dec2(f, args)
    }

    #[inline]
    pub unsafe fn apply_3faa(
        f: *mut EqualElement_i32_equal_to_i32,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> bool {
        DecomposePair_ad20(f, args)
    }

    #[inline]
    pub unsafe fn apply_a2a9(f: *mut EqualElement_mutrtcvoid_Eq, args: *mut pair_49fb) -> bool {
        DecomposePair_1f71(f, args)
    }

    #[inline]
    pub unsafe fn apply_f2b4(f: *mut EqualElement_mutrtcvoid_Eq, args: *mut pair_4984) -> bool {
        DecomposePair_112d(f, args)
    }

    #[inline]
    pub unsafe fn apply_7ee4(f: *mut EqualElement_pair_OpIndex_i32_c3a8, args: *mut pair_1028) -> bool {
        DecomposePair_d7e6(f, args)
    }

    #[inline]
    pub unsafe fn apply_a9da(
        f: *mut EqualElement_string_view_StringEq,
        args: *mut pair_const_string_HeapEntry_ptr,
    ) -> bool {
        DecomposePair_e238(f, args)
    }

    #[inline]
    pub unsafe fn apply_7481(f: *mut EqualElement_u32_equal_to_u32, args: *mut pair_const_u32_u32) -> bool {
        DecomposePair_b375(f, args)
    }

    #[inline]
    pub unsafe fn apply_1615(f: *mut EqualElement_u32_equal_to_u32, args: *mut pair_const_u32_HeapEntry_ptr) -> bool {
        DecomposePair_aaed(f, args)
    }

    #[inline]
    pub unsafe fn apply_8fd1(f: *mut EqualElement_u32_equal_to_u32, args: *mut pair_const_u32_Snapshot) -> bool {
        DecomposePair_fb96(f, args)
    }

    #[inline]
    pub unsafe fn apply_ffda(
        f: *mut EqualElement_u32_equal_to_u32,
        args: *mut pair_const_u32_RegallocLoopInfo,
    ) -> bool {
        DecomposePair_b36d(f, args)
    }

    #[inline]
    pub unsafe fn apply_6899(
        f: *mut EqualElement_usize_equal_to_usize,
        args: *mut pair_const_usize_Handle_HeapNumber,
    ) -> bool {
        DecomposePair_e5d8(f, args)
    }

    #[inline]
    pub unsafe fn apply_012f(f: *mut EqualElement_Isolate_ptr_Eq, args: *mut pair_49fb) -> bool {
        DecomposePair_91cb(f, args)
    }

    #[inline]
    pub unsafe fn apply_e4e3(f: *mut EqualElement_Isolate_ptr_Eq, args: *mut pair_4984) -> bool {
        DecomposePair_5156(f, args)
    }

    #[inline]
    pub unsafe fn apply_2dd8(f: *mut EqualElement_MutablePage_ptr_Eq, args: *mut pair_71a7) -> bool {
        DecomposePair_a418(f, args)
    }

    #[inline]
    pub unsafe fn apply_a136(f: EqualElement_Tagged_HeapObject_KeyEqualSafe, args: *mut pair_30cd) -> bool {
        DecomposePair_a2cd(f, args)
    }

    #[inline]
    pub unsafe fn apply_33e3(
        f: *mut EqualElement_WasmCodePointer_3eea,
        args: *mut pair_const_WasmCodePointer_u32,
    ) -> bool {
        DecomposePair_f2de(f, args)
    }

    #[inline]
    pub unsafe fn apply_259d(f: *mut EqualElement_Block_ptr_Eq, args: *mut pair_const_Block_ptr_BlockPhis) -> bool {
        DecomposePair_b4da(f, args)
    }

    #[inline]
    pub unsafe fn apply_5cd3(
        f: *mut EqualElement_BlockIndex_equal_to_BlockIndex,
        args: *mut pair_const_BlockIndex_035c,
    ) -> bool {
        DecomposePair_9424(f, args)
    }

    #[inline]
    pub unsafe fn apply_65e6(f: *mut EqualElement_MemoryAddress_88ca, args: *mut pair_af3d) -> bool {
        DecomposePair_b942(f, args)
    }

    #[inline]
    pub unsafe fn apply_08b1(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    ) -> bool {
        DecomposePair_d656(f, args)
    }

    #[inline]
    pub unsafe fn apply_cdda(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut __Cr_pair_const_OpIndex_BaseData_24360,
    ) -> bool {
        DecomposePair_66b5(f, args)
    }

    #[inline]
    pub unsafe fn apply_a43e(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_BlockIndex,
    ) -> bool {
        DecomposePair_bbd5(f, args)
    }

    #[inline]
    pub unsafe fn apply_0581(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_22af,
    ) -> bool {
        DecomposePair_e08e(f, args)
    }

    #[inline]
    pub unsafe fn apply_e0ea(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_0ba2,
    ) -> bool {
        DecomposePair_391b(f, args)
    }

    #[inline]
    pub unsafe fn apply_d7d4(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_54da,
    ) -> bool {
        DecomposePair_f10a(f, args)
    }

    #[inline]
    pub unsafe fn apply_17fa_EqualElement_OpIndex_equal_to_OpIndex_ref(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair_const_OpIndex_Deduplicator_ptr,
    ) -> bool {
        DecomposePair_6461(f, args)
    }

    #[inline]
    pub unsafe fn apply_1fd1(
        f: *mut EqualElement_V_String__equal_to_V_String_,
        args: *mut pair_const_V_String__c781,
    ) -> bool {
        DecomposePair_c7ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_7223(f: *mut EqualElement_Abort_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6b49(f, args)
    }

    #[inline]
    pub unsafe fn apply_dfd5(
        f: *mut EqualElement_AllocateElementsArray_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_63a9(f, args)
    }

    #[inline]
    pub unsafe fn apply_7bb7(
        f: *mut EqualElement_AllocationBlock_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ced(f, args)
    }

    #[inline]
    pub unsafe fn apply_014c(
        f: *mut EqualElement_ArgumentsElements_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2f8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_d1e8(
        f: *mut EqualElement_ArgumentsLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3946(f, args)
    }

    #[inline]
    pub unsafe fn apply_5b82(f: *mut EqualElement_8909, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8d89(f, args)
    }

    #[inline]
    pub unsafe fn apply_4e11(
        f: *mut EqualElement_AssertInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1172(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe6e(
        f: *mut EqualElement_AssertPeeled_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_69be(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcb4(
        f: *mut EqualElement_AssertRangeFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_230c(f, args)
    }

    #[inline]
    pub unsafe fn apply_3e67(
        f: *mut EqualElement_AssertRangeInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_898a(f, args)
    }

    #[inline]
    pub unsafe fn apply_543e(
        f: *mut EqualElement_AssumeMap_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_83c8(f, args)
    }

    #[inline]
    pub unsafe fn apply_a3c2(
        f: *mut EqualElement_AssumeType_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dde8(f, args)
    }

    #[inline]
    pub unsafe fn apply_4c29(f: *mut EqualElement_BasicBlock_ptr_Eq, args: *mut pair_b972) -> bool {
        DecomposePair_d5c1(f, args)
    }

    #[inline]
    pub unsafe fn apply_623b(f: *mut EqualElement_BasicBlock_ptr_Eq, args: *mut pair_6e77) -> bool {
        DecomposePair_1839(f, args)
    }

    #[inline]
    pub unsafe fn apply_25b7(f: *mut EqualElement_BasicBlock_ptr_Eq, args: *mut pair_61f4) -> bool {
        DecomposePair_15f7(f, args)
    }

    #[inline]
    pub unsafe fn apply_0bef(
        f: *mut EqualElement_BigIntBinaryOperation_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4fea(f, args)
    }

    #[inline]
    pub unsafe fn apply_6b47(
        f: *mut EqualElement_BigIntCompare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0b9c(f, args)
    }

    #[inline]
    pub unsafe fn apply_9982(
        f: *mut EqualElement_BigIntNegate_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7fd5(f, args)
    }

    #[inline]
    pub unsafe fn apply_f635(
        f: *mut EqualElement_BranchIfFloat64Compare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2791(f, args)
    }

    #[inline]
    pub unsafe fn apply_4859(
        f: *mut EqualElement_BranchIfFloat64IsHole_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6cd4(f, args)
    }

    #[inline]
    pub unsafe fn apply_7360(f: *mut EqualElement_9082, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_713e(f, args)
    }

    #[inline]
    pub unsafe fn apply_4bda(f: *mut EqualElement_d87d, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5b34(f, args)
    }

    #[inline]
    pub unsafe fn apply_bf8d(f: *mut EqualElement_f41a, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_bc46(f, args)
    }

    #[inline]
    pub unsafe fn apply_d671(f: *mut EqualElement_ad00, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0aa8(f, args)
    }

    #[inline]
    pub unsafe fn apply_fd62(
        f: *mut EqualElement_BranchIfInt32Compare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0113(f, args)
    }

    #[inline]
    pub unsafe fn apply_116d(f: *mut EqualElement_78cc, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a56c(f, args)
    }

    #[inline]
    pub unsafe fn apply_4dcb(f: *mut EqualElement_ce5f, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c86e(f, args)
    }

    #[inline]
    pub unsafe fn apply_e92c(
        f: *mut EqualElement_BranchIfJSReceiver_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea16(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b9f(
        f: *mut EqualElement_BranchIfReferenceEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5991(f, args)
    }

    #[inline]
    pub unsafe fn apply_a1e9(
        f: *mut EqualElement_BranchIfRootConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e19e(f, args)
    }

    #[inline]
    pub unsafe fn apply_270b(
        f: *mut EqualElement_BranchIfSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4d4d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b23e(
        f: *mut EqualElement_BranchIfToBooleanTrue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ff94(f, args)
    }

    #[inline]
    pub unsafe fn apply_f50a(
        f: *mut EqualElement_BranchIfTypedArrayBounds_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_38e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_2d54(
        f: *mut EqualElement_BranchIfUint32Compare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7a3e(f, args)
    }

    #[inline]
    pub unsafe fn apply_ff57(
        f: *mut EqualElement_BranchIfUndefinedOrNull_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b97e(f, args)
    }

    #[inline]
    pub unsafe fn apply_4c1a(
        f: *mut EqualElement_BranchIfUndetectable_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1223(f, args)
    }

    #[inline]
    pub unsafe fn apply_ec38(
        f: *mut EqualElement_BuiltinStringFromCharCode_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0c5d(f, args)
    }

    #[inline]
    pub unsafe fn apply_df38(f: *mut EqualElement_5a27, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2590(f, args)
    }

    #[inline]
    pub unsafe fn apply_01be(f: *mut EqualElement_Call_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0d27(f, args)
    }

    #[inline]
    pub unsafe fn apply_198e(
        f: *mut EqualElement_CallBuiltin_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0fd1(f, args)
    }

    #[inline]
    pub unsafe fn apply_52e9(
        f: *mut EqualElement_CallForwardVarargs_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9b3e(f, args)
    }

    #[inline]
    pub unsafe fn apply_d068(
        f: *mut EqualElement_CallKnownApiFunction_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d620(f, args)
    }

    #[inline]
    pub unsafe fn apply_4034(
        f: *mut EqualElement_CallKnownBuiltin_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a83a(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bb7(
        f: *mut EqualElement_CallKnownJSFunction_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8e29(f, args)
    }

    #[inline]
    pub unsafe fn apply_c587(
        f: *mut EqualElement_CallRuntime_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6d1c(f, args)
    }

    #[inline]
    pub unsafe fn apply_b41e(
        f: *mut EqualElement_CallSelf_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_550b(f, args)
    }

    #[inline]
    pub unsafe fn apply_7503(
        f: *mut EqualElement_CallWithArrayLike_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_12e0(f, args)
    }

    #[inline]
    pub unsafe fn apply_b0a2(
        f: *mut EqualElement_CallWithSpread_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8df1(f, args)
    }

    #[inline]
    pub unsafe fn apply_2bc1(f: *mut EqualElement_4e33, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_aaf4(f, args)
    }

    #[inline]
    pub unsafe fn apply_eee4(
        f: *mut EqualElement_ChangeInt32ToFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5801(f, args)
    }

    #[inline]
    pub unsafe fn apply_855f(
        f: *mut EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_153c(f, args)
    }

    #[inline]
    pub unsafe fn apply_e164(
        f: *mut EqualElement_ChangeIntPtrToFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7f14(f, args)
    }

    #[inline]
    pub unsafe fn apply_bef0(
        f: *mut EqualElement_ChangeUint32ToFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d299(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae8f(f: *mut EqualElement_4e3c, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e4df(f, args)
    }

    #[inline]
    pub unsafe fn apply_0efb(f: *mut EqualElement_dc96, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2ab0(f, args)
    }

    #[inline]
    pub unsafe fn apply_4d6f(
        f: *mut EqualElement_CheckConstructResult_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5dcd(f, args)
    }

    #[inline]
    pub unsafe fn apply_6539(f: *mut EqualElement_4b9b, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2c95(f, args)
    }

    #[inline]
    pub unsafe fn apply_7e18(
        f: *mut EqualElement_CheckDetectableCallable_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e960(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ad4(
        f: *mut EqualElement_CheckDynamicValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_881b(f, args)
    }

    #[inline]
    pub unsafe fn apply_6cf9(
        f: *mut EqualElement_CheckFloat64IsSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_687d(f, args)
    }

    #[inline]
    pub unsafe fn apply_73e6_EqualElement_CheckFloat64SameValue_ptr_Eq_ref(
        f: *mut EqualElement_CheckFloat64SameValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_790f(f, args)
    }

    #[inline]
    pub unsafe fn apply_6487(
        f: *mut EqualElement_CheckHeapObject_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4cd3(f, args)
    }

    #[inline]
    pub unsafe fn apply_c659(
        f: *mut EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_565c(f, args)
    }

    #[inline]
    pub unsafe fn apply_bcb9(f: *mut EqualElement_c788, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c2b6(f, args)
    }

    #[inline]
    pub unsafe fn apply_b367(
        f: *mut EqualElement_CheckHomomorphicMap_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_08c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_19ee(
        f: *mut EqualElement_CheckInstanceType_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3c8b(f, args)
    }

    #[inline]
    pub unsafe fn apply_3f5c(
        f: *mut EqualElement_CheckInt32Condition_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d0cc(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fec(
        f: *mut EqualElement_CheckInt32IsSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4f0b(f, args)
    }

    #[inline]
    pub unsafe fn apply_474a(
        f: *mut EqualElement_CheckIntPtrIsSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_db71(f, args)
    }

    #[inline]
    pub unsafe fn apply_6d45(
        f: *mut EqualElement_CheckJSDataViewBounds_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2594(f, args)
    }

    #[inline]
    pub unsafe fn apply_f435(f: *mut EqualElement_70b4, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4b99(f, args)
    }

    #[inline]
    pub unsafe fn apply_b353(
        f: *mut EqualElement_CheckMaglevType_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1bd0(f, args)
    }

    #[inline]
    pub unsafe fn apply_a348(
        f: *mut EqualElement_CheckMaps_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fc04(f, args)
    }

    #[inline]
    pub unsafe fn apply_c932(f: *mut EqualElement_2019, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5dec(f, args)
    }

    #[inline]
    pub unsafe fn apply_06e0(
        f: *mut EqualElement_CheckMapsWithMigration_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5e80(f, args)
    }

    #[inline]
    pub unsafe fn apply_5b55(f: *mut EqualElement_2435, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_28ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_aea9(
        f: *mut EqualElement_CheckNotHole_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2913(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c85(
        f: *mut EqualElement_CheckNotUndefined_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dab1(f, args)
    }

    #[inline]
    pub unsafe fn apply_cd2c(
        f: *mut EqualElement_CheckNumber_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fb06(f, args)
    }

    #[inline]
    pub unsafe fn apply_969b(
        f: *mut EqualElement_CheckSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_34cf(f, args)
    }

    #[inline]
    pub unsafe fn apply_fc54(
        f: *mut EqualElement_CheckString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_18aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb10(
        f: *mut EqualElement_CheckStringOrOddball_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_83e9(f, args)
    }

    #[inline]
    pub unsafe fn apply_1e3e(f: *mut EqualElement_8811, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f6a1(f, args)
    }

    #[inline]
    pub unsafe fn apply_5f16(
        f: *mut EqualElement_CheckSymbol_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_741b(f, args)
    }

    #[inline]
    pub unsafe fn apply_89d6(
        f: *mut EqualElement_CheckTypedArrayBounds_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5b9a(f, args)
    }

    #[inline]
    pub unsafe fn apply_19a4(
        f: *mut EqualElement_CheckTypedArrayValid_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0bec(f, args)
    }

    #[inline]
    pub unsafe fn apply_00e9(
        f: *mut EqualElement_CheckUint32IsSmi_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5a95(f, args)
    }

    #[inline]
    pub unsafe fn apply_64d8(
        f: *mut EqualElement_CheckValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3f2c(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcbf(
        f: *mut EqualElement_CheckValueEqualsInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_04bf(f, args)
    }

    #[inline]
    pub unsafe fn apply_95cf(
        f: *mut EqualElement_CheckValueEqualsString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_838a(f, args)
    }

    #[inline]
    pub unsafe fn apply_27d0(
        f: *mut EqualElement_CheckedFloat64ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_958e(f, args)
    }

    #[inline]
    pub unsafe fn apply_0036(f: *mut EqualElement_622d, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5d71(f, args)
    }

    #[inline]
    pub unsafe fn apply_8ab4(
        f: *mut EqualElement_CheckedFloat64ToUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5d4a(f, args)
    }

    #[inline]
    pub unsafe fn apply_ddd4(f: *mut EqualElement_22a5, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fdfe(f, args)
    }

    #[inline]
    pub unsafe fn apply_d958(f: *mut EqualElement_2fa6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8771(f, args)
    }

    #[inline]
    pub unsafe fn apply_88ed(f: *mut EqualElement_0f82, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0814(f, args)
    }

    #[inline]
    pub unsafe fn apply_a682(f: *mut EqualElement_ac3c, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d3da(f, args)
    }

    #[inline]
    pub unsafe fn apply_736b(
        f: *mut EqualElement_CheckedInt32ToUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dd2c(f, args)
    }

    #[inline]
    pub unsafe fn apply_ff37(
        f: *mut EqualElement_CheckedIntPtrToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b667(f, args)
    }

    #[inline]
    pub unsafe fn apply_0d9c(
        f: *mut EqualElement_CheckedIntPtrToUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6952(f, args)
    }

    #[inline]
    pub unsafe fn apply_54e4(
        f: *mut EqualElement_CheckedInternalizedString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_237c(f, args)
    }

    #[inline]
    pub unsafe fn apply_8db7(f: *mut EqualElement_22c8, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d501(f, args)
    }

    #[inline]
    pub unsafe fn apply_322c(f: *mut EqualElement_6eb7, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_efd2(f, args)
    }

    #[inline]
    pub unsafe fn apply_e39f(f: *mut EqualElement_b641, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e699(f, args)
    }

    #[inline]
    pub unsafe fn apply_e4b1(
        f: *mut EqualElement_CheckedNumberToFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d4e1(f, args)
    }

    #[inline]
    pub unsafe fn apply_2060(
        f: *mut EqualElement_CheckedNumberToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ef6(f, args)
    }

    #[inline]
    pub unsafe fn apply_e3ed(
        f: *mut EqualElement_CheckedObjectToIndex_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d54b(f, args)
    }

    #[inline]
    pub unsafe fn apply_9a47(
        f: *mut EqualElement_CheckedSmiDecrement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5795(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcd1(
        f: *mut EqualElement_CheckedSmiIncrement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc5c(f, args)
    }

    #[inline]
    pub unsafe fn apply_16f3(
        f: *mut EqualElement_CheckedSmiSizedInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f77f(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fa8(
        f: *mut EqualElement_CheckedSmiTagFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fbc3(f, args)
    }

    #[inline]
    pub unsafe fn apply_8e92(
        f: *mut EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0560(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac53(
        f: *mut EqualElement_CheckedSmiTagInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_16c2(f, args)
    }

    #[inline]
    pub unsafe fn apply_d813(
        f: *mut EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c2f6(f, args)
    }

    #[inline]
    pub unsafe fn apply_3531(
        f: *mut EqualElement_CheckedSmiTagUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a464(f, args)
    }

    #[inline]
    pub unsafe fn apply_1960(
        f: *mut EqualElement_CheckedSmiUntag_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_94b9(f, args)
    }

    #[inline]
    pub unsafe fn apply_ea11(
        f: *mut EqualElement_CheckedUint32ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b9dc(f, args)
    }

    #[inline]
    pub unsafe fn apply_cbe3(
        f: *mut EqualElement_CheckpointedJump_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_397d(f, args)
    }

    #[inline]
    pub unsafe fn apply_201b(
        f: *mut EqualElement_ConsStringMap_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b35b(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa99(
        f: *mut EqualElement_ConstantGapMove_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9b4c(f, args)
    }

    #[inline]
    pub unsafe fn apply_40e8(
        f: *mut EqualElement_Construct_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4e29(f, args)
    }

    #[inline]
    pub unsafe fn apply_0a6e(
        f: *mut EqualElement_ConstructForwardVarargs_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2e31(f, args)
    }

    #[inline]
    pub unsafe fn apply_11ad(
        f: *mut EqualElement_ConstructWithSpread_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea84(f, args)
    }

    #[inline]
    pub unsafe fn apply_c375(
        f: *mut EqualElement_ConvertHoleToUndefined_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8cc7(f, args)
    }

    #[inline]
    pub unsafe fn apply_6b2b(
        f: *mut EqualElement_ConvertReceiver_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d348(f, args)
    }

    #[inline]
    pub unsafe fn apply_4655(
        f: *mut EqualElement_CreateArrayLiteral_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b019(f, args)
    }

    #[inline]
    pub unsafe fn apply_4810(
        f: *mut EqualElement_CreateClosure_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4a12(f, args)
    }

    #[inline]
    pub unsafe fn apply_ee6b(
        f: *mut EqualElement_CreateFastArrayElements_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b512(f, args)
    }

    #[inline]
    pub unsafe fn apply_a256(
        f: *mut EqualElement_CreateFunctionContext_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_907c(f, args)
    }

    #[inline]
    pub unsafe fn apply_21a0(
        f: *mut EqualElement_CreateObjectLiteral_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a94e(f, args)
    }

    #[inline]
    pub unsafe fn apply_0415(
        f: *mut EqualElement_CreateRegExpLiteral_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b1aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_6e73(
        f: *mut EqualElement_CreateShallowArrayLiteral_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6852(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c05(f: *mut EqualElement_d29e, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9e19(f, args)
    }

    #[inline]
    pub unsafe fn apply_d468(f: *mut EqualElement_Dead_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0995(f, args)
    }

    #[inline]
    pub unsafe fn apply_e68a(
        f: *mut EqualElement_DeadValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9843(f, args)
    }

    #[inline]
    pub unsafe fn apply_c7fd(
        f: *mut EqualElement_DebugBreak_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_09bd(f, args)
    }

    #[inline]
    pub unsafe fn apply_b9cc(
        f: *mut EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dea8(f, args)
    }

    #[inline]
    pub unsafe fn apply_c647(
        f: *mut EqualElement_DefineNamedOwnGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6bc5(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa66(
        f: *mut EqualElement_DeleteProperty_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_717d(f, args)
    }

    #[inline]
    pub unsafe fn apply_e70b(f: *mut EqualElement_Deopt_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_657f(f, args)
    }

    #[inline]
    pub unsafe fn apply_afb3(f: *mut EqualElement_DeoptFrame_ptr_Eq, args: *mut pair_43c8) -> bool {
        DecomposePair_aa8e(f, args)
    }

    #[inline]
    pub unsafe fn apply_918c(f: *mut EqualElement_e13a, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ff44(f, args)
    }

    #[inline]
    pub unsafe fn apply_97ae(f: *mut EqualElement_1edc, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b35(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fcc(
        f: *mut EqualElement_FastCreateClosure_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_46c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_7ad9(
        f: *mut EqualElement_Float64Abs_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0894(f, args)
    }

    #[inline]
    pub unsafe fn apply_4dcb_EqualElement_Float64Add_ptr_Eq_ref(
        f: *mut EqualElement_Float64Add_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6b8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_73e6(
        f: *mut EqualElement_Float64Compare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f997(f, args)
    }

    #[inline]
    pub unsafe fn apply_b806(
        f: *mut EqualElement_Float64Constant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f3bb(f, args)
    }

    #[inline]
    pub unsafe fn apply_8fc0(
        f: *mut EqualElement_Float64CountLeadingZeros_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_93d9(f, args)
    }

    #[inline]
    pub unsafe fn apply_5741(
        f: *mut EqualElement_Float64Divide_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5259(f, args)
    }

    #[inline]
    pub unsafe fn apply_170d(
        f: *mut EqualElement_Float64Exponentiate_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8b48(f, args)
    }

    #[inline]
    pub unsafe fn apply_7069(
        f: *mut EqualElement_Float64Ieee754Binary_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b579(f, args)
    }

    #[inline]
    pub unsafe fn apply_a6e1(
        f: *mut EqualElement_Float64Ieee754Unary_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_483e(f, args)
    }

    #[inline]
    pub unsafe fn apply_5aac(
        f: *mut EqualElement_Float64Max_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7c29(f, args)
    }

    #[inline]
    pub unsafe fn apply_7a2f(
        f: *mut EqualElement_Float64Min_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e20f(f, args)
    }

    #[inline]
    pub unsafe fn apply_013a(
        f: *mut EqualElement_Float64Modulus_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7cb0(f, args)
    }

    #[inline]
    pub unsafe fn apply_0076(
        f: *mut EqualElement_Float64Multiply_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_54d6(f, args)
    }

    #[inline]
    pub unsafe fn apply_53d7(
        f: *mut EqualElement_Float64Negate_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e4eb(f, args)
    }

    #[inline]
    pub unsafe fn apply_55d7(
        f: *mut EqualElement_Float64Round_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_875a(f, args)
    }

    #[inline]
    pub unsafe fn apply_5845(
        f: *mut EqualElement_Float64RoundToFloat32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_004f(f, args)
    }

    #[inline]
    pub unsafe fn apply_716f(
        f: *mut EqualElement_Float64SameValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f8fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_d895(
        f: *mut EqualElement_Float64SpeculateSafeAdd_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_81ba(f, args)
    }

    #[inline]
    pub unsafe fn apply_1858(
        f: *mut EqualElement_Float64Sqrt_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6515(f, args)
    }

    #[inline]
    pub unsafe fn apply_faf9(
        f: *mut EqualElement_Float64Subtract_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6202(f, args)
    }

    #[inline]
    pub unsafe fn apply_6090(
        f: *mut EqualElement_Float64ToBoolean_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ee9(f, args)
    }

    #[inline]
    pub unsafe fn apply_980a(
        f: *mut EqualElement_Float64ToSilencedFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9728(f, args)
    }

    #[inline]
    pub unsafe fn apply_1141(
        f: *mut EqualElement_Float64ToString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_70e9(f, args)
    }

    #[inline]
    pub unsafe fn apply_d45f(
        f: *mut EqualElement_Float64ToTagged_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_90dd(f, args)
    }

    #[inline]
    pub unsafe fn apply_324a(
        f: *mut EqualElement_Float64ToUint8Clamped_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dac1(f, args)
    }

    #[inline]
    pub unsafe fn apply_f02e(
        f: *mut EqualElement_ForInNext_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_053d(f, args)
    }

    #[inline]
    pub unsafe fn apply_6e80(
        f: *mut EqualElement_ForInPrepare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_401b(f, args)
    }

    #[inline]
    pub unsafe fn apply_7030(
        f: *mut EqualElement_FulfillPromise_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e55d(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bb1(
        f: *mut EqualElement_FunctionEntryStackCheck_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_59e5(f, args)
    }

    #[inline]
    pub unsafe fn apply_59af(f: *mut EqualElement_GapMove_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_30b8(f, args)
    }

    #[inline]
    pub unsafe fn apply_9118(
        f: *mut EqualElement_GeneratorRestoreRegister_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_874f(f, args)
    }

    #[inline]
    pub unsafe fn apply_cdf0(
        f: *mut EqualElement_GeneratorStore_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cbd4(f, args)
    }

    #[inline]
    pub unsafe fn apply_ab59(
        f: *mut EqualElement_GenericAdd_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_80b6(f, args)
    }

    #[inline]
    pub unsafe fn apply_d3e1(
        f: *mut EqualElement_GenericBitwiseAnd_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1580(f, args)
    }

    #[inline]
    pub unsafe fn apply_43d7(
        f: *mut EqualElement_GenericBitwiseNot_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d988(f, args)
    }

    #[inline]
    pub unsafe fn apply_28cf(
        f: *mut EqualElement_GenericBitwiseOr_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_359c(f, args)
    }

    #[inline]
    pub unsafe fn apply_1bde(
        f: *mut EqualElement_GenericBitwiseXor_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ff88(f, args)
    }

    #[inline]
    pub unsafe fn apply_9586(
        f: *mut EqualElement_GenericDecrement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fd75(f, args)
    }

    #[inline]
    pub unsafe fn apply_7763(
        f: *mut EqualElement_GenericDivide_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a1f2(f, args)
    }

    #[inline]
    pub unsafe fn apply_2f20(
        f: *mut EqualElement_GenericEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b767(f, args)
    }

    #[inline]
    pub unsafe fn apply_b451(
        f: *mut EqualElement_GenericExponentiate_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2eec(f, args)
    }

    #[inline]
    pub unsafe fn apply_879a(
        f: *mut EqualElement_GenericGreaterThan_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_03d7(f, args)
    }

    #[inline]
    pub unsafe fn apply_bae3(
        f: *mut EqualElement_GenericGreaterThanOrEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e1f9(f, args)
    }

    #[inline]
    pub unsafe fn apply_223d(
        f: *mut EqualElement_GenericIncrement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6ed5(f, args)
    }

    #[inline]
    pub unsafe fn apply_0070(
        f: *mut EqualElement_GenericLessThan_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_43c2(f, args)
    }

    #[inline]
    pub unsafe fn apply_f4ed(
        f: *mut EqualElement_GenericLessThanOrEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ebca(f, args)
    }

    #[inline]
    pub unsafe fn apply_1028(
        f: *mut EqualElement_GenericModulus_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6ab6(f, args)
    }

    #[inline]
    pub unsafe fn apply_7c76(
        f: *mut EqualElement_GenericMultiply_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5d04(f, args)
    }

    #[inline]
    pub unsafe fn apply_abf0(
        f: *mut EqualElement_GenericNegate_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8119(f, args)
    }

    #[inline]
    pub unsafe fn apply_70a3(
        f: *mut EqualElement_GenericShiftLeft_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_99ea(f, args)
    }

    #[inline]
    pub unsafe fn apply_d602(
        f: *mut EqualElement_GenericShiftRight_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_34c9(f, args)
    }

    #[inline]
    pub unsafe fn apply_71fe(
        f: *mut EqualElement_GenericShiftRightLogical_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fcbc(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae5d(
        f: *mut EqualElement_GenericStrictEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1bdf(f, args)
    }

    #[inline]
    pub unsafe fn apply_df7f(
        f: *mut EqualElement_GenericSubtract_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3b5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_c36b(f: *mut EqualElement_a6a6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6603(f, args)
    }

    #[inline]
    pub unsafe fn apply_7fb8(
        f: *mut EqualElement_GetIterator_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3ed4(f, args)
    }

    #[inline]
    pub unsafe fn apply_33f5(
        f: *mut EqualElement_GetKeyedGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8a41(f, args)
    }

    #[inline]
    pub unsafe fn apply_c3e9(
        f: *mut EqualElement_GetSecondReturnedValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1c20(f, args)
    }

    #[inline]
    pub unsafe fn apply_ef42(
        f: *mut EqualElement_GetTemplateObject_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8042(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe7e(f: *mut EqualElement_9cc8, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4d82(f, args)
    }

    #[inline]
    pub unsafe fn apply_8150(
        f: *mut EqualElement_HasInPrototypeChain_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c5c(f, args)
    }

    #[inline]
    pub unsafe fn apply_95f5(
        f: *mut EqualElement_HeapConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_834a(f, args)
    }

    #[inline]
    pub unsafe fn apply_77cc(
        f: *mut EqualElement_HoleyFloat64Constant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dfca(f, args)
    }

    #[inline]
    pub unsafe fn apply_cb32(f: *mut EqualElement_caad, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a910(f, args)
    }

    #[inline]
    pub unsafe fn apply_b82d(
        f: *mut EqualElement_HoleyFloat64ToTagged_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_71ac(f, args)
    }

    #[inline]
    pub unsafe fn apply_db22(
        f: *mut EqualElement_Identity_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cffb(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae1b(
        f: *mut EqualElement_InitialValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b032(f, args)
    }

    #[inline]
    pub unsafe fn apply_ed89(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
        args: *mut pair_8932,
    ) -> bool {
        DecomposePair_11cb(f, args)
    }

    #[inline]
    pub unsafe fn apply_5c9d(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
        args: *mut pair_a287,
    ) -> bool {
        DecomposePair_5e8a(f, args)
    }

    #[inline]
    pub unsafe fn apply_4419(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9698(f, args)
    }

    #[inline]
    pub unsafe fn apply_9dfd(
        f: *mut EqualElement_Int32AbsWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b004(f, args)
    }

    #[inline]
    pub unsafe fn apply_b4a2(
        f: *mut EqualElement_Int32Add_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5c2e(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a65(
        f: *mut EqualElement_Int32AddWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3edc(f, args)
    }

    #[inline]
    pub unsafe fn apply_759e(
        f: *mut EqualElement_Int32BitwiseAnd_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3cd9(f, args)
    }

    #[inline]
    pub unsafe fn apply_3175(
        f: *mut EqualElement_Int32BitwiseNot_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d5da(f, args)
    }

    #[inline]
    pub unsafe fn apply_55aa(
        f: *mut EqualElement_Int32BitwiseOr_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b1cf(f, args)
    }

    #[inline]
    pub unsafe fn apply_d282(
        f: *mut EqualElement_Int32BitwiseXor_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e570(f, args)
    }

    #[inline]
    pub unsafe fn apply_7c37(
        f: *mut EqualElement_Int32Compare_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4068(f, args)
    }

    #[inline]
    pub unsafe fn apply_9ba3(
        f: *mut EqualElement_Int32Constant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_20a1(f, args)
    }

    #[inline]
    pub unsafe fn apply_5e66(
        f: *mut EqualElement_Int32CountLeadingZeros_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f99c(f, args)
    }

    #[inline]
    pub unsafe fn apply_3b70(
        f: *mut EqualElement_Int32Decrement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3993(f, args)
    }

    #[inline]
    pub unsafe fn apply_062c(f: *mut EqualElement_75e6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b77(f, args)
    }

    #[inline]
    pub unsafe fn apply_a95a(
        f: *mut EqualElement_Int32Divide_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_bb88(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb88(
        f: *mut EqualElement_Int32DivideWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c37(f, args)
    }

    #[inline]
    pub unsafe fn apply_183b(
        f: *mut EqualElement_Int32Increment_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_22ea(f, args)
    }

    #[inline]
    pub unsafe fn apply_fec5(f: *mut EqualElement_a0c4, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7320(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d71(
        f: *mut EqualElement_Int32ModulusWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4d1e(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d95(
        f: *mut EqualElement_Int32Multiply_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0d3f(f, args)
    }

    #[inline]
    pub unsafe fn apply_3fba(f: *mut EqualElement_0b6c, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2000(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ea3(
        f: *mut EqualElement_Int32MultiplyWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1352(f, args)
    }

    #[inline]
    pub unsafe fn apply_9f01(
        f: *mut EqualElement_Int32NegateWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1458(f, args)
    }

    #[inline]
    pub unsafe fn apply_ddcb(
        f: *mut EqualElement_Int32ShiftLeft_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_269d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b075(
        f: *mut EqualElement_Int32ShiftRight_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2731_EqualElement_Int32ShiftRight_ptr_Eq_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_acfe(
        f: *mut EqualElement_Int32ShiftRightLogical_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c86(f, args)
    }

    #[inline]
    pub unsafe fn apply_e241(
        f: *mut EqualElement_Int32Subtract_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7c20(f, args)
    }

    #[inline]
    pub unsafe fn apply_a947(
        f: *mut EqualElement_Int32SubtractWithOverflow_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_62a8(f, args)
    }

    #[inline]
    pub unsafe fn apply_12c6(
        f: *mut EqualElement_Int32ToBoolean_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c040(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa35(
        f: *mut EqualElement_Int32ToNumber_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_29e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_a933(
        f: *mut EqualElement_Int32ToString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ff22(f, args)
    }

    #[inline]
    pub unsafe fn apply_255c(
        f: *mut EqualElement_Int32ToUint8Clamped_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4be5(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb27(
        f: *mut EqualElement_IntPtrConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9435(f, args)
    }

    #[inline]
    pub unsafe fn apply_05fe(
        f: *mut EqualElement_IntPtrToBoolean_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f1d0(f, args)
    }

    #[inline]
    pub unsafe fn apply_fbab(
        f: *mut EqualElement_IntPtrToNumber_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea8d(f, args)
    }

    #[inline]
    pub unsafe fn apply_78bb(f: *mut EqualElement_Jump_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1793(f, args)
    }

    #[inline]
    pub unsafe fn apply_2f19(
        f: *mut EqualElement_JumpLoop_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2b59(f, args)
    }

    #[inline]
    pub unsafe fn apply_2c66(
        f: *mut EqualElement_LoadContextSlot_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cd98(f, args)
    }

    #[inline]
    pub unsafe fn apply_6c09(
        f: *mut EqualElement_LoadContextSlotNoCells_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5055(f, args)
    }

    #[inline]
    pub unsafe fn apply_d0ae(
        f: *mut EqualElement_LoadDataViewByteLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fba1(f, args)
    }

    #[inline]
    pub unsafe fn apply_c4b5(
        f: *mut EqualElement_LoadDataViewDataPointer_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_05fe(f, args)
    }

    #[inline]
    pub unsafe fn apply_536d(
        f: *mut EqualElement_LoadDictionaryField_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fa35(f, args)
    }

    #[inline]
    pub unsafe fn apply_f5ab(f: *mut EqualElement_2e17, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_988b(f, args)
    }

    #[inline]
    pub unsafe fn apply_964e(
        f: *mut EqualElement_LoadDoubleDataViewElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_27df(f, args)
    }

    #[inline]
    pub unsafe fn apply_b52a(f: *mut EqualElement_83ce, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3469(f, args)
    }

    #[inline]
    pub unsafe fn apply_8622(
        f: *mut EqualElement_LoadEnumCacheLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2d1e(f, args)
    }

    #[inline]
    pub unsafe fn apply_6a07(
        f: *mut EqualElement_LoadFixedArrayElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9277(f, args)
    }

    #[inline]
    pub unsafe fn apply_038d(f: *mut EqualElement_246a, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4611(f, args)
    }

    #[inline]
    pub unsafe fn apply_62dd(
        f: *mut EqualElement_LoadFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0bfe(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb71(
        f: *mut EqualElement_LoadGlobal_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_14f5(f, args)
    }

    #[inline]
    pub unsafe fn apply_30b5(f: *mut EqualElement_9ae6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7ac9(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e62(
        f: *mut EqualElement_LoadInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6c0a(f, args)
    }

    #[inline]
    pub unsafe fn apply_4c9f(
        f: *mut EqualElement_LoadInt32DataViewElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8d70(f, args)
    }

    #[inline]
    pub unsafe fn apply_30f3(
        f: *mut EqualElement_LoadNamedFromSuperGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c9a4(f, args)
    }

    #[inline]
    pub unsafe fn apply_4428(
        f: *mut EqualElement_LoadNamedGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7fb0(f, args)
    }

    #[inline]
    pub unsafe fn apply_d61d(f: *mut EqualElement_378c, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7114(f, args)
    }

    #[inline]
    pub unsafe fn apply_022d(f: *mut EqualElement_3ed3, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d4f1(f, args)
    }

    #[inline]
    pub unsafe fn apply_6f66(
        f: *mut container_internal_EqualElement_LoadTaggedField_ptr_Eq_ed3e2,
        args: *mut pair_d024,
    ) -> bool {
        DecomposePair_2a5c(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d29(
        f: *mut container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9465(f, args)
    }

    #[inline]
    pub unsafe fn apply_2379(f: *mut EqualElement_5428, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8e31(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e85(
        f: *mut EqualElement_LoadTypedArrayLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc7f(f, args)
    }

    #[inline]
    pub unsafe fn apply_62ff(
        f: *mut EqualElement_LoadUint32DataViewElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c707(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e08(f: *mut EqualElement_f5be, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f530(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b63(f: *mut EqualElement_46c1, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2921(f, args)
    }

    #[inline]
    pub unsafe fn apply_6cfc(
        f: *mut EqualElement_LogicalNot_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_635c(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ef9(
        f: *mut EqualElement_MajorGCForCompilerTesting_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8815(f, args)
    }

    #[inline]
    pub unsafe fn apply_30b9(
        f: *mut EqualElement_MapPrototypeGet_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_83ec(f, args)
    }

    #[inline]
    pub unsafe fn apply_6aba(
        f: *mut EqualElement_MapPrototypeGetInt32Key_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7ac0(f, args)
    }

    #[inline]
    pub unsafe fn apply_3205(
        f: *mut EqualElement_MaybeGrowFastElements_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_48ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_3d90(
        f: *mut EqualElement_MigrateMapIfNeeded_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5e34(f, args)
    }

    #[inline]
    pub unsafe fn apply_ed8d(
        f: *mut EqualElement_NewConsString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_968d(f, args)
    }

    #[inline]
    pub unsafe fn apply_6253(
        f: *mut EqualElement_NumberToString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_004d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b185(
        f: *mut EqualElement_ObjectField_equal_to_ObjectField,
        args: *mut pair_const_ObjectField_Key,
    ) -> bool {
        DecomposePair_4946(f, args)
    }

    #[inline]
    pub unsafe fn apply_b8f3(
        f: *mut EqualElement_ObjectIsArray_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3d35(f, args)
    }

    #[inline]
    pub unsafe fn apply_61f7(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_94f16,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f0ec(f, args)
    }

    #[inline]
    pub unsafe fn apply_732a(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36,
        args: *mut pair_const_Phi_ptr_0bc8,
    ) -> bool {
        DecomposePair_a691(f, args)
    }

    #[inline]
    pub unsafe fn apply_72ce(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36,
        args: *mut pair_const_Phi_ptr_Phi_ptr,
    ) -> bool {
        DecomposePair_64e2(f, args)
    }

    #[inline]
    pub unsafe fn apply_a247(f: *mut container_internal_EqualElement_Phi_ptr_Eq_96889, args: *mut pair_a4f4) -> bool {
        DecomposePair_694d(f, args)
    }

    #[inline]
    pub unsafe fn apply_e7c9(
        f: *mut EqualElement_ProcessWasmArgument_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_02aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_42bc(f: *mut EqualElement_036b, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_b532(f, args)
    }

    #[inline]
    pub unsafe fn apply_4f7f(f: *mut EqualElement_8bc1, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1c5d(f, args)
    }

    #[inline]
    pub unsafe fn apply_a87a(
        f: *mut EqualElement_RegisterInput_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8feb(f, args)
    }

    #[inline]
    pub unsafe fn apply_8f1b(
        f: *mut EqualElement_RestLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2f38(f, args)
    }

    #[inline]
    pub unsafe fn apply_9878(f: *mut EqualElement_Retain_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_eb56(f, args)
    }

    #[inline]
    pub unsafe fn apply_47f0(f: *mut EqualElement_Return_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2ccf(f, args)
    }

    #[inline]
    pub unsafe fn apply_cf8c(
        f: *mut EqualElement_ReturnedValue_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fd97(f, args)
    }

    #[inline]
    pub unsafe fn apply_86d8(
        f: *mut EqualElement_RootConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a32f(f, args)
    }

    #[inline]
    pub unsafe fn apply_9c1e(f: *mut EqualElement_7a71, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2731(f, args)
    }

    #[inline]
    pub unsafe fn apply_5878(
        f: *mut EqualElement_SetKeyedGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4880(f, args)
    }

    #[inline]
    pub unsafe fn apply_3fe2(
        f: *mut EqualElement_SetNamedGeneric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_94c5(f, args)
    }

    #[inline]
    pub unsafe fn apply_859a(
        f: *mut EqualElement_SetPendingMessage_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7acc(f, args)
    }

    #[inline]
    pub unsafe fn apply_a444(
        f: *mut EqualElement_SetPrototypeHas_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9e0d(f, args)
    }

    #[inline]
    pub unsafe fn apply_2138(
        f: *mut EqualElement_SmiConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_27e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_b909(
        f: *mut EqualElement_SmiToString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_add5(f, args)
    }

    #[inline]
    pub unsafe fn apply_95e3(f: *mut EqualElement_579a, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f227(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa9b(f: *mut EqualElement_148a, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ea8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_340e(f: *mut EqualElement_02a9, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_09e6(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb73(f: *mut EqualElement_6316, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9a87(f, args)
    }

    #[inline]
    pub unsafe fn apply_3af6(f: *mut EqualElement_90c3, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b80(f, args)
    }

    #[inline]
    pub unsafe fn apply_eb70(f: *mut EqualElement_b282, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d1ac(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e30(f: *mut EqualElement_05e9, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4f7b(f, args)
    }

    #[inline]
    pub unsafe fn apply_79d3(
        f: *mut EqualElement_StoreFixedDoubleArrayHole_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2829(f, args)
    }

    #[inline]
    pub unsafe fn apply_4a73(f: *mut EqualElement_14aa, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_16fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_85bf(
        f: *mut EqualElement_StoreFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cb02(f, args)
    }

    #[inline]
    pub unsafe fn apply_29be(
        f: *mut EqualElement_StoreFloat64ContextCell_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a04d(f, args)
    }

    #[inline]
    pub unsafe fn apply_0e5b(
        f: *mut EqualElement_StoreGlobal_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c4e8(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb5f(f: *mut EqualElement_886e, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2d54(f, args)
    }

    #[inline]
    pub unsafe fn apply_51ec(
        f: *mut EqualElement_StoreInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d9c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_b690(
        f: *mut EqualElement_StoreInt32ContextCell_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3a14(f, args)
    }

    #[inline]
    pub unsafe fn apply_29e7_EqualElement_StoreInt32DataViewElement_ptr_Eq_ref(
        f: *mut EqualElement_StoreInt32DataViewElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_da21(f, args)
    }

    #[inline]
    pub unsafe fn apply_0d17(f: *mut EqualElement_dc20, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4736(f, args)
    }

    #[inline]
    pub unsafe fn apply_6a23(
        f: *mut EqualElement_StoreIntTypedArrayElement_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc99(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c1e(
        f: *mut EqualElement_StoreMap_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_48c0(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac3b(
        f: *mut EqualElement_StoreSmiContextCell_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0a1f(f, args)
    }

    #[inline]
    pub unsafe fn apply_7dd4(f: *mut EqualElement_4dfc, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a787(f, args)
    }

    #[inline]
    pub unsafe fn apply_5dfd(f: *mut EqualElement_3645, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_95f6(f, args)
    }

    #[inline]
    pub unsafe fn apply_350f(f: *mut EqualElement_a345, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7933(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7b8(
        f: *mut EqualElement_StringAt_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3199(f, args)
    }

    #[inline]
    pub unsafe fn apply_863f(
        f: *mut EqualElement_StringConcat_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_db7a(f, args)
    }

    #[inline]
    pub unsafe fn apply_a331(
        f: *mut EqualElement_StringEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ec5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_65bb(
        f: *mut EqualElement_StringIndexOf_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e7dc(f, args)
    }

    #[inline]
    pub unsafe fn apply_808f(
        f: *mut EqualElement_StringLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8d80(f, args)
    }

    #[inline]
    pub unsafe fn apply_53da(
        f: *mut EqualElement_StringLocaleCompareIntl_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d939(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7cf(
        f: *mut EqualElement_StringSlice_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6c57(f, args)
    }

    #[inline]
    pub unsafe fn apply_b0f6(
        f: *mut EqualElement_StringSubstring_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f815(f, args)
    }

    #[inline]
    pub unsafe fn apply_3398(f: *mut EqualElement_Switch_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_aa50(f, args)
    }

    #[inline]
    pub unsafe fn apply_b6b8(
        f: *mut EqualElement_TaggedCountLeadingZeros_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_46b9(f, args)
    }

    #[inline]
    pub unsafe fn apply_5641(
        f: *mut EqualElement_TaggedEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5600(f, args)
    }

    #[inline]
    pub unsafe fn apply_1dc2(
        f: *mut EqualElement_TaggedIndexConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e76c(f, args)
    }

    #[inline]
    pub unsafe fn apply_be7a(
        f: *mut EqualElement_TaggedNotEqual_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dd3a(f, args)
    }

    #[inline]
    pub unsafe fn apply_1f64(
        f: *mut EqualElement_TestInstanceOf_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_98fd(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ada(
        f: *mut EqualElement_TestTypeOf_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d9b0(f, args)
    }

    #[inline]
    pub unsafe fn apply_a879(
        f: *mut EqualElement_TestUndetectable_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_bbbb(f, args)
    }

    #[inline]
    pub unsafe fn apply_78a0(f: *mut EqualElement_Throw_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5c26(f, args)
    }

    #[inline]
    pub unsafe fn apply_112c(
        f: *mut EqualElement_ThrowIfNotCallable_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e474(f, args)
    }

    #[inline]
    pub unsafe fn apply_9018(f: *mut EqualElement_407e, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ef10(f, args)
    }

    #[inline]
    pub unsafe fn apply_5f8f(f: *mut EqualElement_bb39, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_efb6(f, args)
    }

    #[inline]
    pub unsafe fn apply_0701(f: *mut EqualElement_976c, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4d49(f, args)
    }

    #[inline]
    pub unsafe fn apply_579e(f: *mut EqualElement_77b5, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1689(f, args)
    }

    #[inline]
    pub unsafe fn apply_48b1(
        f: *mut EqualElement_ToBoolean_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a641(f, args)
    }

    #[inline]
    pub unsafe fn apply_f44a(
        f: *mut EqualElement_ToBooleanLogicalNot_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ecdb(f, args)
    }

    #[inline]
    pub unsafe fn apply_4383(f: *mut EqualElement_ToName_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9534(f, args)
    }

    #[inline]
    pub unsafe fn apply_94db(
        f: *mut EqualElement_ToNumberOrNumeric_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c147(f, args)
    }

    #[inline]
    pub unsafe fn apply_893f(
        f: *mut EqualElement_ToObject_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1669(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe08(
        f: *mut EqualElement_ToString_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f547(f, args)
    }

    #[inline]
    pub unsafe fn apply_e7b8(f: *mut EqualElement_4786, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8139(f, args)
    }

    #[inline]
    pub unsafe fn apply_93dc(
        f: *mut EqualElement_TransitionElementsKind_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a6fd(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b1d(f: *mut EqualElement_baf7, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7295(f, args)
    }

    #[inline]
    pub unsafe fn apply_ad98(f: *mut EqualElement_Trap_ptr_Eq, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_19d5(f, args)
    }

    #[inline]
    pub unsafe fn apply_8501(f: *mut EqualElement_cbc5, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fc58(f, args)
    }

    #[inline]
    pub unsafe fn apply_9946(f: *mut EqualElement_8829, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7f84(f, args)
    }

    #[inline]
    pub unsafe fn apply_9a7e(f: *mut EqualElement_e5e1, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_53b0(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac22(
        f: *mut EqualElement_TruncateFloat64ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_774b(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bcd(f: *mut EqualElement_c711, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7a29(f, args)
    }

    #[inline]
    pub unsafe fn apply_d003(f: *mut EqualElement_99f6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d92d(f, args)
    }

    #[inline]
    pub unsafe fn apply_df3c(
        f: *mut EqualElement_TruncateUint32ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3ad2(f, args)
    }

    #[inline]
    pub unsafe fn apply_949c(f: *mut EqualElement_ad71, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_af05(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b3f(f: *mut EqualElement_c4bc, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0ec4(f, args)
    }

    #[inline]
    pub unsafe fn apply_2dec(
        f: *mut EqualElement_TrustedConstant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d027(f, args)
    }

    #[inline]
    pub unsafe fn apply_9108(
        f: *mut EqualElement_TurbofanStaticAssert_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_67ce(f, args)
    }

    #[inline]
    pub unsafe fn apply_3976(
        f: *mut EqualElement_Uint32Constant_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4252(f, args)
    }

    #[inline]
    pub unsafe fn apply_d166(
        f: *mut EqualElement_Uint32ToNumber_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8d87(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a9c(
        f: *mut EqualElement_Uint32ToUint8Clamped_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8e10(f, args)
    }

    #[inline]
    pub unsafe fn apply_f5c4(f: *mut EqualElement_bd11, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9d76(f, args)
    }

    #[inline]
    pub unsafe fn apply_9ded(
        f: *mut EqualElement_UnsafeFloat64ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_343d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7b6(f: *mut EqualElement_30f6, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c64d(f, args)
    }

    #[inline]
    pub unsafe fn apply_382c(
        f: *mut EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8fe0(f, args)
    }

    #[inline]
    pub unsafe fn apply_4b15(
        f: *mut EqualElement_UnsafeInt32ToUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ffbc(f, args)
    }

    #[inline]
    pub unsafe fn apply_92f0(f: *mut EqualElement_7d3b, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_26b8(f, args)
    }

    #[inline]
    pub unsafe fn apply_a041(f: *mut EqualElement_f956, args: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_23c9(f, args)
    }

    #[inline]
    pub unsafe fn apply_75b2(
        f: *mut EqualElement_UnsafeNumberToFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7c05(f, args)
    }

    #[inline]
    pub unsafe fn apply_0a30(
        f: *mut EqualElement_UnsafeSmiTagFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2085(f, args)
    }

    #[inline]
    pub unsafe fn apply_56fb(
        f: *mut EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c935(f, args)
    }

    #[inline]
    pub unsafe fn apply_5361(
        f: *mut EqualElement_UnsafeSmiTagInt32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2ef0(f, args)
    }

    #[inline]
    pub unsafe fn apply_74c3(
        f: *mut EqualElement_UnsafeSmiTagIntPtr_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e0f0(f, args)
    }

    #[inline]
    pub unsafe fn apply_d57f(
        f: *mut EqualElement_UnsafeSmiTagUint32_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc2d(f, args)
    }

    #[inline]
    pub unsafe fn apply_442a(
        f: *mut EqualElement_UnsafeSmiUntag_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4ef2(f, args)
    }

    #[inline]
    pub unsafe fn apply_af6f(
        f: *mut EqualElement_UnwrapStringWrapper_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_61e8(f, args)
    }

    #[inline]
    pub unsafe fn apply_29ae(
        f: *mut EqualElement_UpdateJSArrayLength_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e83c(f, args)
    }

    #[inline]
    pub unsafe fn apply_e998(f: *mut EqualElement_ValueNode_ptr_Eq, args: *mut pair_const_ValueNode_ptr_isize) -> bool {
        DecomposePair_a389(f, args)
    }

    #[inline]
    pub unsafe fn apply_be3b(f: *mut EqualElement_ValueNode_ptr_Eq, args: *mut pair_36f9) -> bool {
        DecomposePair_6670(f, args)
    }

    #[inline]
    pub unsafe fn apply_8259(f: *mut EqualElement_ValueNode_ptr_Eq, args: *mut pair_a4f4) -> bool {
        DecomposePair_30c4(f, args)
    }

    #[inline]
    pub unsafe fn apply_1bf5(
        f: *mut container_internal_EqualElement_VirtualObject_ptr_Eq_28b24,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3cb9(f, args)
    }

    #[inline]
    pub unsafe fn apply_cd12(
        f: *mut EqualElement_WeakMapPrototypeGet_ptr_Eq,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7ed5(f, args)
    }

    #[inline]
    pub unsafe fn apply_2daa(f: *mut container_internal_HashElement_Hash_1_0_baffa, args: *mut pair_b2d4) -> usize {
        DecomposePair_aa30(f, args)
    }

    #[inline]
    pub unsafe fn apply_203e(f: *mut container_internal_HashElement_Hash_1_0_baffa, args: *mut pair_1880) -> usize {
        DecomposePair_8926(f, args)
    }

    #[inline]
    pub unsafe fn apply_5ef6(f: *mut container_internal_HashElement_Hash_1_0_baffa, args: *mut pair_e08c) -> usize {
        DecomposePair_c783(f, args)
    }

    #[inline]
    pub unsafe fn apply_114d(
        f: *mut container_internal_HashElement_Hash_1_0_457fd,
        args: *mut __Cr_pair_const_AstRawString_ptr_i32_f9723,
    ) -> usize {
        DecomposePair_7bd8(f, args)
    }

    #[inline]
    pub unsafe fn apply_93f9(f: *mut container_internal_HashElement_Hash_1_0_56213, args: *mut pair_895c) -> usize {
        DecomposePair_e0fd(f, args)
    }

    #[inline]
    pub unsafe fn apply_9844(f: *mut container_internal_HashElement_Hash_1_0_15f9d, args: *mut pair_48b0) -> usize {
        DecomposePair_4acb(f, args)
    }

    #[inline]
    pub unsafe fn apply_d4d2(
        f: *mut container_internal_HashElement_Hash_1_0_15f9d,
        args: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b,
    ) -> usize {
        DecomposePair_1707(f, args)
    }

    #[inline]
    pub unsafe fn apply_a9bf(f: *mut container_internal_HashElement_Hash_1_0_136d6, args: *mut pair_3fd4) -> usize {
        DecomposePair_0218(f, args)
    }

    #[inline]
    pub unsafe fn apply_03b0(
        f: *mut container_internal_HashElement_Hash_1_0_21181,
        args: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
    ) -> usize {
        DecomposePair_11a0(f, args)
    }

    #[inline]
    pub unsafe fn apply_58c3(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, args: *mut pair_49fb) -> usize {
        DecomposePair_b0a1(f, args)
    }

    #[inline]
    pub unsafe fn apply_3a33(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, args: *mut pair_4984) -> usize {
        DecomposePair_19f5(f, args)
    }

    #[inline]
    pub unsafe fn apply_dee4(
        f: *mut container_internal_HashElement_Hash_1_0_951fb,
        args: *mut pair_const_Block_ptr_BlockPhis,
    ) -> usize {
        DecomposePair_643d(f, args)
    }

    #[inline]
    pub unsafe fn apply_8013(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, args: *mut pair_b972) -> usize {
        DecomposePair_2355(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a45(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, args: *mut pair_6e77) -> usize {
        DecomposePair_eabf(f, args)
    }

    #[inline]
    pub unsafe fn apply_eb36(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, args: *mut pair_61f4) -> usize {
        DecomposePair_0f08(f, args)
    }

    #[inline]
    pub unsafe fn apply_0859(f: *mut container_internal_HashElement_Hash_1_0_952bd, args: *mut pair_43c8) -> usize {
        DecomposePair_acf4(f, args)
    }

    #[inline]
    pub unsafe fn apply_939b(f: *mut container_internal_HashElement_Hash_1_0_edef3, args: *mut pair_8932) -> usize {
        DecomposePair_b333(f, args)
    }

    #[inline]
    pub unsafe fn apply_ec59(f: *mut container_internal_HashElement_Hash_1_0_edef3, args: *mut pair_a287) -> usize {
        DecomposePair_1bab(f, args)
    }

    #[inline]
    pub unsafe fn apply_f7f2(f: *mut container_internal_HashElement_Hash_1_0_6a1ba, args: *mut pair_d024) -> usize {
        DecomposePair_4036(f, args)
    }

    #[inline]
    pub unsafe fn apply_1177(
        f: *mut container_internal_HashElement_Hash_1_0_6c81c,
        args: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> usize {
        DecomposePair_8db3(f, args)
    }

    #[inline]
    pub unsafe fn apply_41be(
        f: *mut container_internal_HashElement_Hash_1_0_07abe,
        args: *mut pair_const_Phi_ptr_0bc8,
    ) -> usize {
        DecomposePair_fd49(f, args)
    }

    #[inline]
    pub unsafe fn apply_4e5f(
        f: *mut container_internal_HashElement_Hash_1_0_07abe,
        args: *mut pair_const_Phi_ptr_Phi_ptr,
    ) -> usize {
        DecomposePair_dc21(f, args)
    }

    #[inline]
    pub unsafe fn apply_f431(
        f: *mut container_internal_HashElement_Hash_1_0_241d2,
        args: *mut pair_const_ValueNode_ptr_isize,
    ) -> usize {
        DecomposePair_71f5(f, args)
    }

    #[inline]
    pub unsafe fn apply_6e40(f: *mut container_internal_HashElement_Hash_1_0_241d2, args: *mut pair_36f9) -> usize {
        DecomposePair_8baf(f, args)
    }

    #[inline]
    pub unsafe fn apply_d3f6(f: *mut container_internal_HashElement_Hash_1_0_241d2, args: *mut pair_a4f4) -> usize {
        DecomposePair_f5d3(f, args)
    }

    #[inline]
    pub unsafe fn apply_29e7(f: *mut HashElement_StringHash_1_0, args: *mut pair_const_string_HeapEntry_ptr) -> usize {
        DecomposePair_5241(f, args)
    }

    #[inline]
    pub unsafe fn apply_b03f(f: *mut HashElement_Hash_i32_1_0, args: *mut pair_const_i32_9ae8) -> usize {
        DecomposePair_15fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_dd3e(f: *mut HashElement_Hash_i32_1_0, args: *mut pair_const_i32_HeapEntry_ptr) -> usize {
        DecomposePair_8080(f, args)
    }

    #[inline]
    pub unsafe fn apply_344d(
        f: *mut HashElement_Hash_i32_1_0,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> usize {
        DecomposePair_cdd1(f, args)
    }

    #[inline]
    pub unsafe fn apply_cbc2(
        f: *mut HashElement_Hash_i32_1_0,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> usize {
        DecomposePair_72bd(f, args)
    }

    #[inline]
    pub unsafe fn apply_f1c0(
        f: *mut HashElement_Hash_i32_1_0,
        args: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> usize {
        DecomposePair_d80d(f, args)
    }

    #[inline]
    pub unsafe fn apply_f013(f: *mut HashElement_Hash_pair_OpIndex_i32_1_0, args: *mut pair_1028) -> usize {
        DecomposePair_f100(f, args)
    }

    #[inline]
    pub unsafe fn apply_9698(f: *mut HashElement_Hash_u32_1_0, args: *mut pair_const_u32_u32) -> usize {
        DecomposePair_6af3(f, args)
    }

    #[inline]
    pub unsafe fn apply_c317(f: *mut HashElement_Hash_u32_1_0, args: *mut pair_const_u32_HeapEntry_ptr) -> usize {
        DecomposePair_7b4e(f, args)
    }

    #[inline]
    pub unsafe fn apply_30a6(f: *mut HashElement_Hash_u32_1_0, args: *mut pair_const_u32_Snapshot) -> usize {
        DecomposePair_22be(f, args)
    }

    #[inline]
    pub unsafe fn apply_17fa(f: *mut HashElement_Hash_u32_1_0, args: *mut pair_const_u32_RegallocLoopInfo) -> usize {
        DecomposePair_e6bd(f, args)
    }

    #[inline]
    pub unsafe fn apply_a43d(
        f: *mut HashElement_Hash_usize_1_0,
        args: *mut pair_const_usize_Handle_HeapNumber,
    ) -> usize {
        DecomposePair_41f3(f, args)
    }

    #[inline]
    pub unsafe fn apply_de85(
        f: *mut HashElement_Hash_WasmCodePointer_1_0,
        args: *mut pair_const_WasmCodePointer_u32,
    ) -> usize {
        DecomposePair_5577(f, args)
    }

    #[inline]
    pub unsafe fn apply_928d(f: *mut HashElement_Hash_BlockIndex_1_0, args: *mut pair_const_BlockIndex_035c) -> usize {
        DecomposePair_1448(f, args)
    }

    #[inline]
    pub unsafe fn apply_df5a(f: *mut HashElement_Hash_MemoryAddress_1_0, args: *mut pair_af3d) -> usize {
        DecomposePair_02d1(f, args)
    }

    #[inline]
    pub unsafe fn apply_5ac6(
        f: *mut HashElement_Hash_OpIndex_1_0,
        args: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    ) -> usize {
        DecomposePair_c5b1(f, args)
    }

    #[inline]
    pub unsafe fn apply_f47c(
        f: *mut HashElement_Hash_OpIndex_1_0,
        args: *mut __Cr_pair_const_OpIndex_BaseData_24360,
    ) -> usize {
        DecomposePair_1c28(f, args)
    }

    #[inline]
    pub unsafe fn apply_fc11(f: *mut HashElement_Hash_OpIndex_1_0, args: *mut pair_const_OpIndex_BlockIndex) -> usize {
        DecomposePair_628c(f, args)
    }

    #[inline]
    pub unsafe fn apply_5544(f: *mut HashElement_Hash_OpIndex_1_0, args: *mut pair_const_OpIndex_22af) -> usize {
        DecomposePair_d8c2(f, args)
    }

    #[inline]
    pub unsafe fn apply_e686(f: *mut HashElement_Hash_OpIndex_1_0, args: *mut pair_const_OpIndex_0ba2) -> usize {
        DecomposePair_3652(f, args)
    }

    #[inline]
    pub unsafe fn apply_709a(f: *mut HashElement_Hash_OpIndex_1_0, args: *mut pair_const_OpIndex_54da) -> usize {
        DecomposePair_4335(f, args)
    }

    #[inline]
    pub unsafe fn apply_21d4(
        f: *mut HashElement_Hash_OpIndex_1_0,
        args: *mut pair_const_OpIndex_Deduplicator_ptr,
    ) -> usize {
        DecomposePair_98a9(f, args)
    }

    #[inline]
    pub unsafe fn apply_852b(f: *mut HashElement_Hash_V_String__1_0, args: *mut pair_const_V_String__c781) -> usize {
        DecomposePair_90e2(f, args)
    }

    #[inline]
    pub unsafe fn apply_b6ca(f: *mut HashElement_Hash_ObjectField_1_0, args: *mut pair_const_ObjectField_Key) -> usize {
        DecomposePair_3747(f, args)
    }

    #[inline]
    pub unsafe fn apply_d92d(
        f: *mut HashElement_hash_BasePage_ptr_0_8,
        args: *mut pair_const_BasePage_ptr_isize,
    ) -> usize {
        DecomposePair_8718(f, args)
    }

    #[inline]
    pub unsafe fn apply_d47e(f: HashElement_hash_MutablePage_ptr_0_8, args: *mut pair_71a7) -> usize {
        DecomposePair_e19a(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c40(f: HashElement_Hasher_0_8, args: *mut pair_30cd) -> usize { DecomposePair_b1bc(f, args) }

    #[inline]
    pub unsafe fn apply_42f6(
        f: *mut raw_hash_set_3842_EmplaceDecomposable,
        args: *mut *const HeapObjectHeader,
        args_3: *mut TraceDescriptor,
    ) -> __Cr_pair_iterator_bool_bf394 {
        DecomposePair_f6b9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_bc06(
        f: *mut raw_hash_set_cc36_EmplaceDecomposable,
        args: *mut *const HeapObjectHeader,
        args_3: *mut CppGraphBuilderImpl_WrapperInfo,
    ) -> __Cr_pair_iterator_bool_2d4fc {
        DecomposePair_3711(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ba7f(
        f: *mut raw_hash_set_6822_EmplaceDecomposable,
        args: *mut *const AstRawString,
        args_3: *mut i32,
    ) -> __Cr_pair_iterator_bool_6612e {
        DecomposePair_d412(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ad83(
        f: *mut raw_hash_set_026a_EmplaceDecomposable,
        args: *mut pair_d9f1,
    ) -> __Cr_pair_iterator_bool_6266b {
        DecomposePair_3b2a(f, args)
    }

    #[inline]
    pub unsafe fn apply_68e8(
        f: *mut raw_hash_set_8a71_EmplaceDecomposable,
        args: *mut *const NodeBase,
        args_3: *mut MaglevGraphLabeller_NodeInfo,
    ) -> __Cr_pair_iterator_bool_a006f {
        DecomposePair_106b(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_5b93(
        f: *mut raw_hash_set_1302_EmplaceDecomposable,
        args: *const *mut BasePage,
        args_3: *mut isize,
    ) -> __Cr_pair_iterator_bool_eb07a {
        DecomposePair_18d9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ba05(
        f: *mut raw_hash_set_78a6_EmplaceDecomposable,
        args: *mut pair_i32_1389,
    ) -> __Cr_pair_iterator_bool_81ff6 {
        DecomposePair_ae7d(f, args)
    }

    #[inline]
    pub unsafe fn apply_bbe9(
        f: *mut raw_hash_set_3816_EmplaceDecomposable,
        args: *mut i32,
        args_3: *mut *mut HeapEntry,
    ) -> __Cr_pair_iterator_bool_a3036 {
        DecomposePair_fa4e(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_c8b6(
        f: *mut raw_hash_set_8904_EmplaceDecomposable,
        args: *mut pair_OpIndex_i32,
        args_3: *mut SnapshotTableKey_0019,
    ) -> __Cr_pair_iterator_bool_b212c {
        DecomposePair_5bb1(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_pair_u32_u32(
        f: *mut raw_hash_set_c8d2_EmplaceDecomposable,
        args: *mut pair_u32_u32,
    ) -> __Cr_pair_iterator_bool_41c72 {
        DecomposePair_EmplaceDecomposable_pair_u32_u32(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa5a(
        f: *mut raw_hash_set_84ce_EmplaceDecomposable,
        args: *mut u32,
        args_3: *mut *mut HeapEntry,
    ) -> __Cr_pair_iterator_bool_fc32b {
        DecomposePair_a4dd(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u32_Snapshot(
        f: *mut raw_hash_set_FlatHashMapPolicy_u32_Snapshot_EmplaceDecomposable,
        args: *mut u32,
        args_3: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    ) -> __Cr_pair_iterator_bool_9debe {
        DecomposePair_EmplaceDecomposable_u32_Snapshot(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u32_Zone_ptr(
        f: *mut raw_hash_set_1ad9_EmplaceDecomposable,
        args: *mut u32,
        args_3: *mut *mut Zone,
    ) -> __Cr_pair_iterator_bool_d41d8 {
        DecomposePair_EmplaceDecomposable_u32_Zone_ptr(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_880b(
        f: *mut raw_hash_set_89de_EmplaceDecomposable,
        args: *mut pair_usize_Handle_HeapNumber,
    ) -> __Cr_pair_iterator_bool_030b1 {
        DecomposePair_f069(f, args)
    }

    #[inline]
    pub unsafe fn apply_b3af(
        f: *mut raw_hash_set_6dd8_EmplaceDecomposable,
        args: *const *mut Isolate,
        args_3: *mut vector_PooledVirtualMemory,
    ) -> __Cr_pair_iterator_bool_b29af {
        DecomposePair_1756(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_86b1(
        f: *mut raw_hash_set_1bc9_EmplaceDecomposable,
        args: *const *mut Isolate,
        args_3: *mut vector_PooledPage,
    ) -> __Cr_pair_iterator_bool_ce12d {
        DecomposePair_74eb(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_da26(
        f: *mut raw_hash_set_2e8c_EmplaceDecomposable,
        args: *const *mut MutablePage,
        args_3: *mut unique_ptr_TypedSlots,
    ) -> __Cr_pair_iterator_bool_babf6 {
        DecomposePair_3f9c(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_4bc6(
        f: *mut raw_hash_set_acbb_EmplaceDecomposable,
        args: *mut WasmCodePointer,
        args_3: *mut u32,
    ) -> __Cr_pair_iterator_bool_95f45 {
        DecomposePair_0c73(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_fe33(
        f: *mut raw_hash_set_8d60_EmplaceDecomposable,
        args: *mut *mut Block,
        args_3: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) -> __Cr_pair_iterator_bool_c787b {
        DecomposePair_abf9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_6b12(
        f: *mut raw_hash_set_795e_EmplaceDecomposable,
        args: *mut pair_MemoryAddress_3e64,
    ) -> __Cr_pair_iterator_bool_e6929 {
        DecomposePair_20a4(f, args)
    }

    #[inline]
    pub unsafe fn apply_8ef6(
        f: *mut raw_hash_set_5e65_EmplaceDecomposable,
        args: *mut pair_OpIndex_BaseData,
    ) -> __Cr_pair_iterator_bool_ff541 {
        DecomposePair_77af(f, args)
    }

    #[inline]
    pub unsafe fn apply_b61c(
        f: *mut raw_hash_set_8f82_EmplaceDecomposable,
        args: *mut pair_const_OpIndex_BlockIndex,
    ) -> __Cr_pair_iterator_bool_8ce0f {
        DecomposePair_6fd6(f, args)
    }

    #[inline]
    pub unsafe fn apply_590b(
        f: *mut raw_hash_set_f65d_EmplaceDecomposable,
        args: *mut pair_OpIndex_bb46,
    ) -> __Cr_pair_iterator_bool_ed246 {
        DecomposePair_4120(f, args)
    }

    #[inline]
    pub unsafe fn apply_19f7(
        f: *mut raw_hash_set_6103_EmplaceDecomposable,
        args: *mut pair_OpIndex_6a5b,
    ) -> __Cr_pair_iterator_bool_15f7a {
        DecomposePair_84be(f, args)
    }

    #[inline]
    pub unsafe fn apply_2c49(
        f: *mut raw_hash_set_66dd_EmplaceDecomposable,
        args: *mut pair_OpIndex_fc65,
    ) -> __Cr_pair_iterator_bool_e3ccd {
        DecomposePair_7ece(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb19(
        f: *mut raw_hash_set_4d9d_EmplaceDecomposable,
        args: *mut pair_V_String__9a23,
    ) -> __Cr_pair_iterator_bool_01fe7 {
        DecomposePair_792f(f, args)
    }

    #[inline]
    pub unsafe fn apply_2dcb(
        f: *mut raw_hash_set_687d_EmplaceDecomposable,
        args: *mut *mut DeoptFrame,
        args_3: *mut pair_Register_i32,
    ) -> __Cr_pair_iterator_bool_646ed {
        DecomposePair_ad32(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_6b70(
        f: *mut raw_hash_set_872d_EmplaceDecomposable,
        args: *mut pair_0f8d,
    ) -> __Cr_pair_iterator_bool_53a16 {
        DecomposePair_9699(f, args)
    }

    #[inline]
    pub unsafe fn apply_bac7(
        f: *mut raw_hash_set_fabf_EmplaceDecomposable,
        args: *mut pair_ObjectField_Key,
    ) -> __Cr_pair_iterator_bool_cefbe {
        DecomposePair_3b56(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b23(
        f: *mut raw_hash_set_f401_EmplaceDecomposable,
        args: *mut *mut ValueNode,
        args_3: *mut isize,
    ) -> __Cr_pair_iterator_bool_411a8 {
        DecomposePair_83c6(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ad71(
        f: *mut raw_hash_set_b329_EmplaceDecomposable,
        args: *mut *mut ValueNode,
        args_3: *mut *mut BasicBlock,
    ) -> __Cr_pair_iterator_bool_2bf16 {
        DecomposePair_773c(f, args, args_3)
    }

    #[inline]
    pub unsafe fn value_6f1f(kv: *mut pair_e08c) -> *mut *mut HeapEntry { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_d898(kv: *mut pair_48b0) -> *mut *const AllocateOp { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_const_AllocateOp_ptr_u32(kv: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b) -> *mut u32 {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_14f7(kv: *mut pair_3fd4) -> *mut *const BasicBlock { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_const_NodeBase_ptr_NodeInfo(
        kv: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
    ) -> *mut MaglevGraphLabeller_NodeInfo {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_i32_HeapEntry_ptr(kv: *mut pair_const_i32_HeapEntry_ptr) -> *mut *mut HeapEntry {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_efc6d(
        kv: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> *mut ParallelMoveResolver_Register_0_GapMoveTargets {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_5428f(
        kv: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> *mut ParallelMoveResolver_Register_1_GapMoveTargets {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_cd973(
        kv: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_string_HeapEntry_ptr(kv: *mut pair_const_string_HeapEntry_ptr) -> *mut *mut HeapEntry {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_u32_Snapshot(kv: *mut pair_const_u32_Snapshot) -> *mut SnapshotTable_ValueNode_ptr_Snapshot {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_Isolate_ptr_14f3(kv: *mut pair_49fb) -> *mut vector_PooledVirtualMemory {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_Isolate_ptr_vector_PooledPage(kv: *mut pair_4984) -> *mut vector_PooledPage {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_BlockIndex_a166(
        kv: *mut pair_const_BlockIndex_035c,
    ) -> *mut optional_ZoneVector_pair_Variable_OpIndex {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_OpIndex_ZoneVector_OpIndex(
        kv: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    ) -> *mut ZoneVector_OpIndex {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_OpIndex_BlockIndex(kv: *mut pair_const_OpIndex_BlockIndex) -> *mut BlockIndex {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_OpIndex_Deduplicator_ptr(
        kv: *mut pair_const_OpIndex_Deduplicator_ptr,
    ) -> *mut *mut StringEscapeAnalysisReducer_6c3f_Deduplicator {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_V_String__ac96(kv: *mut pair_const_V_String__c781) -> *mut pair_ElidedStringPart_2c67 {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_BasicBlock_ptr_ca9b(kv: *mut pair_b972) -> *mut *mut ZoneVector_pair_Phi_ptr_Key {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_BasicBlock_ptr_MaybeSnapshot(kv: *mut pair_6e77) -> *mut FieldValuesTable_MaybeSnapshot {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_BasicBlock_ptr_BasicBlock_ptr(kv: *mut pair_61f4) -> *mut *mut BasicBlock {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_8bf5(kv: *mut pair_8932) -> *mut *mut BasicBlock { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_f9fb(kv: *mut pair_a287) -> *mut CandidateStatus { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_894b(kv: *mut pair_d024) -> *mut *mut ValueNode { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_NodeBase_ptr_Snapshot(
        kv: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> *mut FieldValuesTable_Snapshot {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_ObjectField_Key(kv: *mut pair_const_ObjectField_Key) -> *mut Key { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_Phi_ptr_1cbc(
        kv: *mut pair_const_Phi_ptr_0bc8,
    ) -> *mut SnapshotTableKey_ValueNode_ptr_NoKeyData {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_Phi_ptr_Phi_ptr(kv: *mut pair_const_Phi_ptr_Phi_ptr) -> *mut *mut Phi { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_ValueNode_ptr_isize(kv: *mut pair_const_ValueNode_ptr_isize) -> *mut isize {
        &raw mut (*kv).second
    }

    #[inline]
    pub unsafe fn value_ValueNode_ptr_ValueNode_ptr(kv: *mut pair_a4f4) -> *mut *mut ValueNode { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_WasmCodePointer_u32(kv: *const pair_const_WasmCodePointer_u32) -> *const u32 {
        &raw const (*kv).second
    }

    #[inline]
    pub unsafe fn value_Phi_ptr_6434(
        kv: *const pair_const_Phi_ptr_0bc8,
    ) -> *const SnapshotTableKey_ValueNode_ptr_NoKeyData {
        &raw const (*kv).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_076b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_52c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_70ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_const_AstRawString_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_5feb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_d221 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_const_AllocateOp_ptr_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_41c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_BasePage_ptr_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_i32_2a0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_i32_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_pair_OpIndex_i32_b5c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_string_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_u32_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_u32_Snapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_u32_RegallocLoopInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_usize_Handle_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Isolate_ptr_6324 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Isolate_ptr_vector_PooledPage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_MutablePage_ptr_50d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_2488 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_WasmCodePointer_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Block_ptr_BlockPhis {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_BlockIndex_6995 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_MemoryAddress_f479 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_BaseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_BlockIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_259d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_2593 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_6535 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_OpIndex_Deduplicator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_V_String__6c52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_BasicBlock_ptr_2bac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_4b81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_3027 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_3f27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_NodeBase_ptr_Snapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_ObjectField_Key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Phi_ptr_04f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_Phi_ptr_Phi_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_ValueNode_ptr_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr {
    pub _empty: u8,
}

impl FlatHashMapPolicy_076b {
    #[inline]
    pub unsafe fn construct_57a7(
        alloc_: *mut allocator_8e21,
        slot: *mut map_slot_type_ea21,
        args: *mut *const HeapObjectHeader,
        args_4: *mut TraceDescriptor,
    ) {
        map_slot_policy_ac5c::construct_71be(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_52c1 {
    #[inline]
    pub unsafe fn construct_946a(
        alloc_: *mut allocator_1ef3,
        slot: *mut map_slot_type_f3c9,
        args: *mut *const HeapObjectHeader,
        args_4: *mut CppGraphBuilderImpl_WrapperInfo,
    ) {
        map_slot_policy_459b::construct_3188(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_70ff {
    #[inline]
    pub unsafe fn construct_be12(
        alloc_: *mut allocator_d3c4,
        slot: *mut map_slot_type_8f8b,
        args: *mut *const HeapObjectHeader,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_ca3e::construct_4929(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn construct_5937(
        alloc_: *mut ZoneAllocator_pair_const_AstRawString_ptr_i32,
        slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        args: *mut *const AstRawString,
        args_4: *mut i32,
    ) {
        map_slot_policy_const_AstRawString_ptr_i32::construct_a8a2(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_5feb {
    #[inline]
    pub unsafe fn construct_cee0(
        alloc_: *mut ZoneAllocator_3628,
        slot: *mut map_slot_type_d038,
        args: *mut *const Instruction,
        args_4: *mut SourcePosition,
    ) {
        map_slot_policy_e601::construct_b23a(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_d221 {
    #[inline]
    pub unsafe fn construct_1643(
        alloc_: *mut ZoneAllocator_6e76,
        slot: *mut map_slot_type_97c2,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_AllocateOp_ptr_ref_28f9e,
        args_5: *mut tuple,
    ) {
        map_slot_policy_a65a::construct_1152(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn construct_1ee0(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_AllocateOp_ptr_ref_95c9f,
        args_5: *mut tuple,
    ) {
        map_slot_policy_const_AllocateOp_ptr_u32::construct_3735(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_41c9 {
    #[inline]
    pub unsafe fn construct_8bd1(
        alloc_: *mut ZoneAllocator_4cc7,
        slot: *mut map_slot_type_1216,
        args: *mut *const BasicBlock,
        args_4: *mut *const BasicBlock,
    ) {
        map_slot_policy_cfa9::construct_d7d6(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo {
    #[inline]
    pub unsafe fn construct_22ed(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_NodeBase_ptr_ref,
        args_5: *mut tuple,
    ) {
        map_slot_policy_const_NodeBase_ptr_NodeInfo::construct_229a(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_b42b(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        args: *mut *const NodeBase,
        args_4: *mut MaglevGraphLabeller_NodeInfo,
    ) {
        map_slot_policy_const_NodeBase_ptr_NodeInfo::construct_85d0(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn construct_2b9d(
        alloc_: *mut allocator_pair_const_BasePage_ptr_isize,
        slot: *mut map_slot_type_BasePage_ptr_isize,
        args: *const *mut BasePage,
        args_4: *mut isize,
    ) {
        map_slot_policy_BasePage_ptr_isize::construct_a223(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_i32_2a0c {
    #[inline]
    pub unsafe fn construct_7ad8(
        alloc_: *mut ZoneAllocator_7e77,
        slot: *mut map_slot_type_i32_ec83,
        args: *mut i32,
        args_4: *mut DoublyThreadedList_ed9f,
    ) {
        map_slot_policy_i32_1556::construct_0f99(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_i32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn construct_c823(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        slot: *mut map_slot_type_i32_HeapEntry_ptr,
        args: *const i32,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_i32_HeapEntry_ptr::construct_96ae(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f9c1(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        slot: *mut map_slot_type_i32_HeapEntry_ptr,
        args: *mut i32,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_i32_HeapEntry_ptr::construct_5d77(alloc_, slot, args, args_4);
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d {
    #[inline]
    pub unsafe fn construct_93bd(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_map_slot_policy_i32_GapMoveTargets_3f687::construct_e64a(alloc_, slot, args, args_4, args_5);
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d {
    #[inline]
    pub unsafe fn construct_f69f(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_map_slot_policy_i32_GapMoveTargets_b4b47::construct_d67d(alloc_, slot, args, args_4, args_5);
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 {
    #[inline]
    pub unsafe fn construct_3874(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_map_slot_policy_i32_GapMoveTargets_1c071::construct_dda2(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_pair_OpIndex_i32_b5c0 {
    #[inline]
    pub unsafe fn construct_25f7(
        alloc_: *mut ZoneAllocator_6557,
        slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        args: *mut pair_OpIndex_i32,
        args_4: *mut SnapshotTableKey_0019,
    ) {
        map_slot_policy_pair_OpIndex_i32_1c4a::construct_f3bb(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn construct_a91d(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
        args: *const *const i8,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_string_HeapEntry_ptr::construct_1a49(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn construct_fd66(
        alloc_: *mut ZoneAllocator_pair_const_u32_u32,
        slot: *mut map_slot_type_u32_u32,
        args: *mut u32,
        args_4: *mut u32,
    ) {
        map_slot_policy_u32_u32::construct_556b(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_u32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn construct_5598(
        alloc_: *mut allocator_pair_const_u32_HeapEntry_ptr,
        slot: *mut map_slot_type_u32_HeapEntry_ptr,
        args: *mut u32,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_u32_HeapEntry_ptr::construct_54ef(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn construct_364b(
        alloc_: *mut allocator_pair_const_u32_Snapshot,
        slot: *mut map_slot_type_u32_Snapshot,
        args: *mut u32,
        args_4: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    ) {
        map_slot_policy_u32_Snapshot::construct_bfc0(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_u32_RegallocLoopInfo {
    #[inline]
    pub unsafe fn construct_b25b(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        slot: *mut map_slot_type_u32_RegallocLoopInfo,
        args: *mut u32,
        args_4: *mut *mut Zone,
    ) {
        map_slot_policy_u32_RegallocLoopInfo::construct_89db(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_usize_Handle_HeapNumber {
    #[inline]
    pub unsafe fn construct_4fef(
        alloc_: *mut allocator_684c,
        slot: *mut map_slot_type_usize_Handle_HeapNumber,
        args: *mut usize,
        args_4: *mut Handle_HeapNumber,
    ) {
        map_slot_policy_usize_Handle_HeapNumber::construct_e61c(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Isolate_ptr_6324 {
    #[inline]
    pub unsafe fn construct_bba9(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type_Isolate_ptr_e1d7,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Isolate_ptr_ref_f22b8,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Isolate_ptr_000a::construct_ddda(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_9172(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type_Isolate_ptr_e1d7,
        args: *const *mut Isolate,
        args_4: *mut vector_PooledVirtualMemory,
    ) {
        map_slot_policy_Isolate_ptr_000a::construct_a8af(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Isolate_ptr_vector_PooledPage {
    #[inline]
    pub unsafe fn construct_3b41(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Isolate_ptr_ref_f22b8,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Isolate_ptr_vector_PooledPage::construct_cb95(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_595b(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        args: *const *mut Isolate,
        args_4: *mut vector_PooledPage,
    ) {
        map_slot_policy_Isolate_ptr_vector_PooledPage::construct_906c(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_MutablePage_ptr_50d0 {
    #[inline]
    pub unsafe fn construct_cf91(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type_MutablePage_ptr_9767,
        args: *const *mut MutablePage,
        args_4: *mut unique_ptr_TypedSlots,
    ) {
        map_slot_policy_MutablePage_ptr_9c86::construct_c4e5(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_2488 {
    #[inline]
    pub unsafe fn construct_c747(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type_2485,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_Tagged_HeapObject_ref,
        args_5: *mut tuple,
    ) {
        map_slot_policy_73fc::construct_7de7(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_WasmCodePointer_u32 {
    #[inline]
    pub unsafe fn construct_67b2(
        alloc_: *mut allocator_pair_const_WasmCodePointer_u32,
        slot: *mut map_slot_type_WasmCodePointer_u32,
        args: *mut WasmCodePointer,
        args_4: *mut u32,
    ) {
        map_slot_policy_WasmCodePointer_u32::construct_5b7b(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn construct_4fd6(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        slot: *mut map_slot_type_Block_ptr_BlockPhis,
        args: *mut *mut Block,
        args_4: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        map_slot_policy_Block_ptr_BlockPhis::construct_04b2(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_BlockIndex_6995 {
    #[inline]
    pub unsafe fn construct_cdc9(
        alloc_: *mut ZoneAllocator_2b35,
        slot: *mut map_slot_type_BlockIndex_f6c8,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_BlockIndex_ref,
        args_5: *mut tuple,
    ) {
        map_slot_policy_BlockIndex_36d4::construct_8475(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_MemoryAddress_f479 {
    #[inline]
    pub unsafe fn construct_70dc(
        alloc_: *mut ZoneAllocator_93c7,
        slot: *mut map_slot_type_MemoryAddress_ece3,
        args: *mut MemoryAddress,
        args_4: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
        map_slot_policy_MemoryAddress_dd47::construct_762c(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex {
    #[inline]
    pub unsafe fn construct_9d75(
        alloc_: *mut ZoneAllocator_9377,
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        args: *const OpIndex,
        args_4: *mut *mut Zone,
    ) {
        map_slot_policy_OpIndex_ZoneVector_OpIndex::construct_653e(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_BaseData {
    #[inline]
    pub unsafe fn construct_92f5(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        slot: *mut map_slot_type_OpIndex_BaseData,
        args: *mut OpIndex,
        args_4: *mut BaseData,
    ) {
        map_slot_policy_OpIndex_BaseData::construct_be95(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn construct_19e3(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type_OpIndex_BlockIndex,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_OpIndex_ref_edc3d,
        args_5: *mut tuple,
    ) {
        map_slot_policy_OpIndex_BlockIndex::construct_e9ee(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_a960(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type_OpIndex_BlockIndex,
        args: *const OpIndex,
        args_4: *mut BlockIndex,
    ) {
        map_slot_policy_OpIndex_BlockIndex::construct_d8ca(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_259d {
    #[inline]
    pub unsafe fn construct_3274(
        alloc_: *mut ZoneAllocator_5e4d,
        slot: *mut map_slot_type_OpIndex_ca8e,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_bool_NoKeyData,
    ) {
        map_slot_policy_OpIndex_dde6::construct_fdf0(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_2593 {
    #[inline]
    pub unsafe fn construct_34b9(
        alloc_: *mut ZoneAllocator_9cbb,
        slot: *mut map_slot_type_OpIndex_10c9,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_MapMaskAndOr_NoKeyData,
    ) {
        map_slot_policy_OpIndex_dbe4::construct_1136(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_6535 {
    #[inline]
    pub unsafe fn construct_3903(
        alloc_: *mut ZoneAllocator_6244,
        slot: *mut map_slot_type_OpIndex_167a,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_ValueType_NoKeyData,
    ) {
        map_slot_policy_OpIndex_6225::construct_72a8(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_OpIndex_Deduplicator_ptr {
    #[inline]
    pub unsafe fn construct_356a(
        alloc_: *mut ZoneAllocator_3338,
        slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_OpIndex_ref_edc3d,
        args_5: *mut tuple,
    ) {
        map_slot_policy_OpIndex_Deduplicator_ptr::construct_c767(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_V_String__6c52 {
    #[inline]
    pub unsafe fn construct_415e(
        alloc_: *mut ZoneAllocator_e75c,
        slot: *mut map_slot_type_V_String__7626,
        args: *mut V_String_,
        args_4: *mut pair_ElidedStringPart_2c67,
    ) {
        map_slot_policy_V_String__de47::construct_3cf8(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_2bac {
    #[inline]
    pub unsafe fn construct_0b6b(
        alloc_: *mut ZoneAllocator_7189,
        slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        args: *mut *mut BasicBlock,
        args_4: *mut *mut rt::c_void,
    ) {
        map_slot_policy_BasicBlock_ptr_1a18::construct_b269(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn construct_c577(
        alloc_: *mut ZoneAllocator_941c,
        slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_6e816,
        args_5: *mut tuple,
    ) {
        map_slot_policy_BasicBlock_ptr_MaybeSnapshot::construct_5dd5(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn construct_4093(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_f136f,
        args_5: *mut tuple,
    ) {
        map_slot_policy_BasicBlock_ptr_BasicBlock_ptr::construct_4c2c(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_9054(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_6e816,
        args_5: *mut tuple,
    ) {
        map_slot_policy_BasicBlock_ptr_BasicBlock_ptr::construct_0684(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_c40c(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_feb13,
        args_5: *mut tuple,
    ) {
        map_slot_policy_BasicBlock_ptr_BasicBlock_ptr::construct_d794(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32 {
    #[inline]
    pub unsafe fn construct_181c(
        alloc_: *mut ZoneAllocator_de54,
        slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        args: *mut *mut DeoptFrame,
        args_4: *mut pair_Register_i32,
    ) {
        map_slot_policy_DeoptFrame_ptr_pair_Register_i32::construct_6bc3(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_4b81 {
    #[inline]
    pub unsafe fn construct_ea95(
        alloc_: *mut ZoneAllocator_eebc,
        slot: *mut map_slot_type_4a2a,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_InlinedAllocation_ptr_ref_59b71,
        args_5: *mut tuple,
    ) {
        map_slot_policy_3f1d::construct_39fb(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_3027 {
    #[inline]
    pub unsafe fn construct_5819(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_InlinedAllocation_ptr_ref_59b71,
        args_5: *mut tuple,
    ) {
        map_slot_policy_cda9::construct_cdfc(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_2936(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *mut *mut InlinedAllocation,
        args_4: *mut CandidateStatus,
    ) {
        map_slot_policy_cda9::construct_1c0f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aaf9(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *mut *mut InlinedAllocation,
        args_4: *mut CandidateStatus,
    ) {
        map_slot_policy_cda9::construct_5603(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_3f27 {
    #[inline]
    pub unsafe fn construct_cb48(
        alloc_: *mut ZoneAllocator_2516,
        slot: *mut map_slot_type_a6d8,
        args: *mut *mut LoadTaggedField,
        args_4: *mut *mut ValueNode,
    ) {
        map_slot_policy_7e43::construct_e690(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn construct_5c21(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Abort,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f6d1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b472(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocateElementsArray,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e975(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b7c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocationBlock,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5660(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4f13(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4e7a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1664(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c789(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_800c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_560c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3c39(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertPeeled,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7cfd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f43(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a77b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84b8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3c5e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1682(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5a2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_25f0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e77a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5528(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntBinaryOperation,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f34d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8f60(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntCompare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dc2b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8f8c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntNegate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3ec5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0a26(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3acc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0793(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1685(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fbac(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7f14(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b70(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_577b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_01d8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9098(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_beb1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32BitwiseAndNonZero,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c36d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2788(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_878e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e436(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6c6e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d846(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfIntPtrToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5e3b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c103(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfJSReceiver,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1d60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2955(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfReferenceEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_97e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a65(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfRootConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a31f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_68fe(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3af8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea43(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_488e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23af(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfTypedArrayBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_502c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c1c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUint32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_daf6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bda5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndefinedOrNull,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a97(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_eaf9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndetectable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fe7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_679d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringFromCharCode,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_928f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d277(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_140b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b089(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Call,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5af8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f258(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallBuiltin,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_398f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b9c0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallForwardVarargs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_576a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c91(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownApiFunction,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0971(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88de(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownBuiltin,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cb12(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7105(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownJSFunction,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_15ab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b87(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallRuntime,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_534a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a760(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallSelf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_348c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1198(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithArrayLike,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_705c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7f8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithSpread,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0bf1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f8a5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeFloat64ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3e27(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9d33(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e470(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3d66(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_176e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e3f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeIntPtrToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0b2d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf08(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_413d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b6c9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8e8e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c6a7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckCacheIndicesNotCleared,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c817(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_29e5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckConstructResult,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1284(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7d8d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDerivedConstructResult,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3712(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb44(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDetectableCallable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0d30(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1977(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDynamicValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e27a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1a52(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_999f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bde3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64SameValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1384(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b0df(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHeapObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c354(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9a23(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_21b7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a2a1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b034(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3907(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHomomorphicMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8e65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3923(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInstanceType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4e99(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9530(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32Condition,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b401(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5739(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0f16(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c102(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckIntPtrIsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3b95(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a922(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSDataViewBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8b73(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e038(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSReceiverOrNullOrUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_308e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4dac(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaglevType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b4d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b2f7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaps,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_80de(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d43b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithAlreadyLoadedMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_54fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9db5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigration,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0bea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d664(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigrationAndDeopt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_722c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e35(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_58d2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0a41(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b7b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a1f9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_316c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4244(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9022(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3931(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_72e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a19(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrOddball,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_125e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7455(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrStringWrapper,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5217(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b780(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSymbol,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0700(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c8f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_41fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3eab(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayValid,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1ef6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a37(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckUint32IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b8ef(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e05(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8f63(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1713(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2c31(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e9b3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9264(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fc54(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5358(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a430(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b58c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b41e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8d90(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d076(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4997(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bd0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfc4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6684(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c636(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d262(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1151(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInt32ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1488(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b710(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_297d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d8d0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dcf1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_874f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInternalizedString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d005(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2a2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7ebf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_028a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5dd2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e96(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2acf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dd93(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_852f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1384(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c795(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bdd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedObjectToIndex,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9592(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiDecrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8273(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b69(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiIncrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7409(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74ae(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3542(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c322(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_eb65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aba3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0a25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74df(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e86e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5c4e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagIntPtr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4ecd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_440b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b43c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea6a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiUntag,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2d0b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fd77(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedUint32ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_be33(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2b98(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckpointedJump,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2162(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1647(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConsStringMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2479(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_311d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstantGapMove,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4a2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4599(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Construct,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_47c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4c22(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructForwardVarargs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6d73(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a1a2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructWithSpread,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1db3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf91(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertHoleToUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b78a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bad7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertReceiver,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bc55(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1b1a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateArrayLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dc0d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_319b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateClosure,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_151c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19af(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFastArrayElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_54c1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bbc7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFunctionContext,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fea7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5490(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateObjectLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_595e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_408a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateRegExpLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fe37(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_10b1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowArrayLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ab6b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_20ed(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowObjectLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cbc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bac5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Dead,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0b47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c26c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeadValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a791(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_547f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DebugBreak,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_889f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c4f1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineKeyedOwnGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0f26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a823(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineNamedOwnGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_863c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c345(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeleteProperty,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a733(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f002(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Deopt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_01ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_55b6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut EnsureWritableFastElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5c0e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e9c4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ExtendPropertiesBackingStore,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_19f7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aec7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FastCreateClosure,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_aa8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84d5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Abs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cd92(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d32(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Add,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e5b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f19(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_977b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3911(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6cbc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c1e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64CountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b6a9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_288d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Divide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a9e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac07(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Exponentiate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7d45(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_952c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Binary,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_893a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23ef(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Unary,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e1b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Max,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8569(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cd9c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Min,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8b72(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47fc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Modulus,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a2f0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f00a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Multiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fdbb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3af9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Negate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a783(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cc4d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Round,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0cfc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a00(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64RoundToFloat32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3bed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1853(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SameValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7e0d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c3f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SpeculateSafeAdd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_84ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c476(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Sqrt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a273(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_65f3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Subtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b806(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f56(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9555(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c108(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToSilencedFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0e10(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1302(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7de3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_14db(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToTagged,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d032(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a300(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5847(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b125(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInNext,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3343(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5b17(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInPrepare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4ea8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfa5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FulfillPromise,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e13d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a29e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FunctionEntryStackCheck,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_190a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c135(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GapMove,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c05a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_83b0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorRestoreRegister,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_faf2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4d7c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorStore,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_88ad(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6df1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericAdd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_50d8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e755(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseAnd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fd1f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_340b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e776(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_717d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseOr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3837(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0030(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseXor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7d58(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a88(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDecrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cde3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dcc5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDivide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8f72(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cad0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_873e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e992(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericExponentiate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b574(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_30fd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThan,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e48c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4db6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThanOrEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5c2f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b857(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericIncrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_20e2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a39(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThan,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_34fa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_036a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThanOrEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b80d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a08(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericModulus,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f120(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d86(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericMultiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4436(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b90a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericNegate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5f86(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac3b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftLeft,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9cc9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1450(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRight,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_67aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_04da(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRightLogical,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1065(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d12(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericStrictEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c7fc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2eaa(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericSubtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7580(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f967(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetContinuationPreservedEmbedderData,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a7e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4025(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetIterator,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2081(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2b4c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetKeyedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3159(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0076(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetSecondReturnedValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fdf7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3bf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetTemplateObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3b84(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_178d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HandleNoHeapWritesInterrupt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_76e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f44c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HasInPrototypeChain,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7dda(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5898(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HeapConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9230(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f25(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c708(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e3bf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64IsUndefinedOrHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ca0a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ec7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64ToTagged,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b57e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cb2f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Identity,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_62e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6c8a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut InitialValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2422(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0307(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AbsWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_50f3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94e6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Add,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a3e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9e8c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AddWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_db55(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0371(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseAnd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f6eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_138f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_65c2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5fb2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseOr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_02b3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5dd8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseXor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_df00(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_771d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_931c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a687(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2566(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ed2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32CountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_abbd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1460(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Decrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_673f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cef7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DecrementWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_79d2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ead7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Divide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_77aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1165(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DivideWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_85c9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_313c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Increment,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c290(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea49(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32IncrementWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2091(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c211(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ModulusWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4c29(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d905(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Multiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0310(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bacf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyOverflownBits,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7961(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_525f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9b48(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_532f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32NegateWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c7dc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_be92(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftLeft,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a8a7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_82e5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRight,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1c2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1d5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRightLogical,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_41f5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3cc4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Subtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7039(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a82(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32SubtractWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ca77(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_54af(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e46d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1fe9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8925(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ebd0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d2fe(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d9c4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_424f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70e3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ba42(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0bd6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f301(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ecb8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4753(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3245(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Jump,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b143(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9a5d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut JumpLoop,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_610a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_21e8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_42ca(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_928e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlotNoCells,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4553(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0df8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewByteLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a9ea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_381d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewDataPointer,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7f30(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6c25(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDictionaryField,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6162(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bb8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0292(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleDataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a4db(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f255(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b13b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f705(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadEnumCacheLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3836(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3857(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1b1e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_767c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_be6c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a163(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3f44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8b9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadGlobal,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0714(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b343(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadHoleyFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1110(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_021a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fc44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f08c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c2d1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b60(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedFromSuperGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_563b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a3e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2dbf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bbc6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5b2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c024(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c5b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8510(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedField,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6c0c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d86a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedFieldByFieldIndex,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c87a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_353c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTypedArrayLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b39d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_433f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUint32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a59(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_31bb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2dc2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0898(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0931(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a19a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LogicalNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_007e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ae6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MajorGCForCompilerTesting,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f352(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5131(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGet,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_52d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1d01(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGetInt32Key,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7ddc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e88c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MaybeGrowFastElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6ffb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84e1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MigrateMapIfNeeded,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_613e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7a8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NewConsString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5764(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8603(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NumberToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_566c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_54b6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ObjectIsArray,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f3fa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb3f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ProcessWasmArgument,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b023(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e6d9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForLoop,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3917(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a62(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForReturn,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e018(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4253(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RegisterInput,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bbd1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47f1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RestLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cac7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0fd3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Retain,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_549a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fbb8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Return,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ef3d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c62b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReturnedValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4a7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfa7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RootConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8ca1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a6f9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetContinuationPreservedEmbedderData,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_53e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1673(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetKeyedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_16cc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b9f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetNamedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4045(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8229(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPendingMessage,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b9e2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b67a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPrototypeHas,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5002(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98ba(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_798e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_66eb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c98b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8443(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreContextSlotWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6e69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4fa3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e129(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_163c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleDataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7edb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aa25(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5d7f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b748(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6eed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_90d0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5e91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23b9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a8d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7708(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a613(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9e58(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedHoleyDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_23d6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cc2a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0665(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fadd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64ContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c48c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c4ed(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreGlobal,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d43b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98f9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInArrayLiteralGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d269(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a9cf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a474(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f625(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32ContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ea66(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3e8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a612(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4614(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5a2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2e8f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7764(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5c25(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e941(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9b02(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreSmiContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7975(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f846(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldNoWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f811(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8054(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d0ea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15c0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3873(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_26d6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringAt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_29eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d539(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringConcat,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ef26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aff3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3c10(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ed7d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringIndexOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1783(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a126(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d2bc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8dd4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLocaleCompareIntl,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ff69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a530(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSlice,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8aa1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4099(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSubstring,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9ac6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3c83(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Switch,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_60a9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e9f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedCountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f50(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9743(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3dca(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5294(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedIndexConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7326(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4727(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedNotEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5080(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a849(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestInstanceOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1023(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_02cc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestTypeOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a235(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0205(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestUndetectable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_78c3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9de6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Throw,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5af4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7dc6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotCallable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fea0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e797(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotSuperConstructor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f604(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc89(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fabc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5726(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2ab8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b621(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0ef0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2944(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_39a3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a9a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBooleanLogicalNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ae47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a222(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToName,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1c93(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d6d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToNumberOrNumeric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_315b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_422c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_abbb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8be6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_644a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f36d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionAndStoreArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b712(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f4a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKind,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c1da(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7955(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKindOrCheckMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_685b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c7d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Trap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9665(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93d7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1f57(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c0b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_86d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8d7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64AsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_52a3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ee42(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_884d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ab47(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_00a5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bc5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0264(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60c4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUint32ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_268e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0820(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_33b5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b769(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_15d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac02(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TrustedConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f281(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1ecc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TurbofanStaticAssert,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_21e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7a1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_742d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a2cd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5658(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc94(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_334e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_03aa(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4f04(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d5c5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1ea7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da36(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8638(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6822(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cb27(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f59(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeInt32ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_df1d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94d7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_884b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19e3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3a21(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d069(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c5ec(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_71ac(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f2f4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fda4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f591(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_608b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_71e4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f232(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagIntPtr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6393(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c3e0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2ff7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_722f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiUntag,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dd91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2870(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnwrapStringWrapper,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b02d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_45ac(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UpdateJSArrayLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_03ab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e6a2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut VirtualObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ccbd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6037(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut WeakMapPrototypeGet,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e50f(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_ObjectField_Key {
    #[inline]
    pub unsafe fn construct_59f9(
        alloc_: *mut ZoneAllocator_pair_const_ObjectField_Key,
        slot: *mut map_slot_type_ObjectField_Key,
        args: *mut ObjectField,
        args_4: *mut Key,
    ) {
        map_slot_policy_ObjectField_Key::construct_8bcf(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Phi_ptr_04f0 {
    #[inline]
    pub unsafe fn construct_3caf(
        alloc_: *mut ZoneAllocator_f68d,
        slot: *mut map_slot_type_Phi_ptr_2336,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Phi_ptr_1dad::construct_ca5a(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn construct_0de7(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Phi_ptr_Phi_ptr::construct_4ecb(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_b77c(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_dabd2,
        args_5: *mut tuple,
    ) {
        map_slot_policy_Phi_ptr_Phi_ptr::construct_210a(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn construct_837a(
        alloc_: *mut ZoneAllocator_pair_const_ValueNode_ptr_isize,
        slot: *mut map_slot_type_ValueNode_ptr_isize,
        args: *mut *mut ValueNode,
        args_4: *mut isize,
    ) {
        map_slot_policy_ValueNode_ptr_isize::construct_d0b7(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn construct_cb68(
        alloc_: *mut ZoneAllocator_40c4,
        slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        args: *mut *mut ValueNode,
        args_4: *mut *mut BasicBlock,
    ) {
        map_slot_policy_ValueNode_ptr_BasicBlock_ptr::construct_e0ec(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn construct_4e8c(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        map_slot_policy_ValueNode_ptr_ValueNode_ptr::construct_4252(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_ff6d(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_ValueNode_ptr_ref_a0eaa,
        args_5: *mut tuple,
    ) {
        map_slot_policy_ValueNode_ptr_ValueNode_ptr::construct_b31c(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_6c56(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_ValueNode_ptr_ref_f9667,
        args_5: *mut tuple,
    ) {
        map_slot_policy_ValueNode_ptr_ValueNode_ptr::construct_03cb(alloc_, slot, args, args_4, args_5);
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d {
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_25cf(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_3f687::destroy_56fa(alloc_, slot)
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d {
    #[inline]
    pub unsafe fn destroy_2a37(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_b4b47::destroy_6ed0(alloc_, slot)
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 {
    #[inline]
    pub unsafe fn destroy_9548(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_1c071::destroy_3660(alloc_, slot)
    }
}

impl FlatHashMapPolicy_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn destroy_3ea2(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
    ) -> false_type {
        map_slot_policy_string_HeapEntry_ptr::destroy_3ddc(alloc_, slot)
    }
}

impl FlatHashMapPolicy_Isolate_ptr_6324 {
    #[inline]
    pub unsafe fn destroy_2bd9(alloc_: *mut allocator_1d69, slot: *mut map_slot_type_Isolate_ptr_e1d7) -> false_type {
        map_slot_policy_Isolate_ptr_000a::destroy_81ba(alloc_, slot)
    }
}

impl FlatHashMapPolicy_Isolate_ptr_vector_PooledPage {
    #[inline]
    pub unsafe fn destroy_4796(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) -> false_type {
        map_slot_policy_Isolate_ptr_vector_PooledPage::destroy_2c58(alloc_, slot)
    }
}

impl FlatHashMapPolicy_MutablePage_ptr_50d0 {
    #[inline]
    pub unsafe fn destroy_27f7(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type_MutablePage_ptr_9767,
    ) -> false_type {
        map_slot_policy_MutablePage_ptr_9c86::destroy_29e8(alloc_, slot)
    }
}

impl FlatHashMapPolicy_2488 {
    #[inline]
    pub unsafe fn destroy_20ff(alloc_: *mut allocator_5983, slot: *mut map_slot_type_2485) -> false_type {
        map_slot_policy_73fc::destroy_fbf4(alloc_, slot)
    }
}

impl FlatHashMapPolicy_BlockIndex_6995 {
    #[inline]
    pub unsafe fn destroy_bf9c(
        alloc_: *mut ZoneAllocator_2b35,
        slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> false_type {
        map_slot_policy_BlockIndex_36d4::destroy_4476(alloc_, slot)
    }
}

impl FlatHashMapPolicy_076b {
    #[inline]
    pub unsafe fn transfer_7547(
        alloc_: *mut allocator_8e21,
        new_slot: *mut map_slot_type_ea21,
        old_slot: *mut map_slot_type_ea21,
    ) -> true_type {
        map_slot_policy_ac5c::transfer_b17d(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_52c1 {
    #[inline]
    pub unsafe fn transfer_c5ec(
        alloc_: *mut allocator_1ef3,
        new_slot: *mut map_slot_type_f3c9,
        old_slot: *mut map_slot_type_f3c9,
    ) -> true_type {
        map_slot_policy_459b::transfer_2b2b(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_70ff {
    #[inline]
    pub unsafe fn transfer_554c(
        alloc_: *mut allocator_d3c4,
        new_slot: *mut map_slot_type_8f8b,
        old_slot: *mut map_slot_type_8f8b,
    ) -> true_type {
        map_slot_policy_ca3e::transfer_78db(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn transfer_add0(
        alloc_: *mut ZoneAllocator_pair_const_AstRawString_ptr_i32,
        new_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        old_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
    ) -> true_type {
        map_slot_policy_const_AstRawString_ptr_i32::transfer_946b(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_5feb {
    #[inline]
    pub unsafe fn transfer_929d(
        alloc_: *mut ZoneAllocator_3628,
        new_slot: *mut map_slot_type_d038,
        old_slot: *mut map_slot_type_d038,
    ) -> true_type {
        map_slot_policy_e601::transfer_5a11(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_d221 {
    #[inline]
    pub unsafe fn transfer_9344(
        alloc_: *mut ZoneAllocator_6e76,
        new_slot: *mut map_slot_type_97c2,
        old_slot: *mut map_slot_type_97c2,
    ) -> true_type {
        map_slot_policy_a65a::transfer_f3b3(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn transfer_2bab(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        new_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        old_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
    ) -> true_type {
        map_slot_policy_const_AllocateOp_ptr_u32::transfer_3648(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_41c9 {
    #[inline]
    pub unsafe fn transfer_ea9b(
        alloc_: *mut ZoneAllocator_4cc7,
        new_slot: *mut map_slot_type_1216,
        old_slot: *mut map_slot_type_1216,
    ) -> true_type {
        map_slot_policy_cfa9::transfer_c651(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo {
    #[inline]
    pub unsafe fn transfer_98a7(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        new_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        old_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
    ) -> true_type {
        map_slot_policy_const_NodeBase_ptr_NodeInfo::transfer_353a(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn transfer_74a0(
        alloc_: *mut allocator_pair_const_BasePage_ptr_isize,
        new_slot: *mut map_slot_type_BasePage_ptr_isize,
        old_slot: *mut map_slot_type_BasePage_ptr_isize,
    ) -> true_type {
        map_slot_policy_BasePage_ptr_isize::transfer_5860(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_i32_2a0c {
    #[inline]
    pub unsafe fn transfer_79c4(
        alloc_: *mut ZoneAllocator_7e77,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
    ) -> false_type {
        map_slot_policy_i32_1556::transfer_fdf1(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_i32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn transfer_b494(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_i32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_i32_HeapEntry_ptr,
    ) -> true_type {
        map_slot_policy_i32_HeapEntry_ptr::transfer_1324(alloc_, new_slot, old_slot)
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d {
    #[inline]
    pub unsafe fn transfer_b845(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_3f687::transfer_65cf(alloc_, new_slot, old_slot)
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d {
    #[inline]
    pub unsafe fn transfer_97c8(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_b4b47::transfer_3a43(alloc_, new_slot, old_slot)
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 {
    #[inline]
    pub unsafe fn transfer_88db(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) -> false_type {
        container_internal_map_slot_policy_i32_GapMoveTargets_1c071::transfer_1d78(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_pair_OpIndex_i32_b5c0 {
    #[inline]
    pub unsafe fn transfer_e5df(
        alloc_: *mut ZoneAllocator_6557,
        new_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        old_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
    ) -> false_type {
        map_slot_policy_pair_OpIndex_i32_1c4a::transfer_3d6b(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn transfer_1ab8(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        new_slot: *mut map_slot_type_string_HeapEntry_ptr,
        old_slot: *mut map_slot_type_string_HeapEntry_ptr,
    ) -> false_type {
        map_slot_policy_string_HeapEntry_ptr::transfer_3308(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_pair_const_u32_u32(
        alloc_: *mut ZoneAllocator_pair_const_u32_u32,
        new_slot: *mut map_slot_type_u32_u32,
        old_slot: *mut map_slot_type_u32_u32,
    ) -> true_type {
        map_slot_policy_u32_u32::transfer_ZoneAllocator_pair_const_u32_u32(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_u32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn transfer_5459(
        alloc_: *mut allocator_pair_const_u32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_u32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_u32_HeapEntry_ptr,
    ) -> true_type {
        map_slot_policy_u32_HeapEntry_ptr::transfer_1925(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn transfer_470c(
        alloc_: *mut allocator_pair_const_u32_Snapshot,
        new_slot: *mut map_slot_type_u32_Snapshot,
        old_slot: *mut map_slot_type_u32_Snapshot,
    ) -> true_type {
        map_slot_policy_u32_Snapshot::transfer_8797(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_u32_RegallocLoopInfo {
    #[inline]
    pub unsafe fn transfer_f263(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type_u32_RegallocLoopInfo,
        old_slot: *mut map_slot_type_u32_RegallocLoopInfo,
    ) -> false_type {
        map_slot_policy_u32_RegallocLoopInfo::transfer_95be(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_usize_Handle_HeapNumber {
    #[inline]
    pub unsafe fn transfer_0fd7(
        alloc_: *mut allocator_684c,
        new_slot: *mut map_slot_type_usize_Handle_HeapNumber,
        old_slot: *mut map_slot_type_usize_Handle_HeapNumber,
    ) -> true_type {
        map_slot_policy_usize_Handle_HeapNumber::transfer_8936(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Isolate_ptr_6324 {
    #[inline]
    pub unsafe fn transfer_allocator_i8(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
    ) -> false_type {
        map_slot_policy_Isolate_ptr_000a::transfer_allocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_e274(
        alloc_: *mut allocator_1d69,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
    ) -> false_type {
        map_slot_policy_Isolate_ptr_000a::transfer_e01e(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Isolate_ptr_vector_PooledPage {
    #[inline]
    pub unsafe fn transfer_allocator_i8(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) -> false_type {
        map_slot_policy_Isolate_ptr_vector_PooledPage::transfer_allocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_b11b(
        alloc_: *mut allocator_4abe,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) -> false_type {
        map_slot_policy_Isolate_ptr_vector_PooledPage::transfer_8fbd(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_MutablePage_ptr_50d0 {
    #[inline]
    pub unsafe fn transfer_506f(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type_MutablePage_ptr_9767,
        old_slot: *mut map_slot_type_MutablePage_ptr_9767,
    ) -> false_type {
        map_slot_policy_MutablePage_ptr_9c86::transfer_35b8(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_2488 {
    #[inline]
    pub unsafe fn transfer_53b0(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type_2485,
        old_slot: *mut map_slot_type_2485,
    ) -> false_type {
        map_slot_policy_73fc::transfer_2652(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_WasmCodePointer_u32 {
    #[inline]
    pub unsafe fn transfer_28c9(
        alloc_: *mut allocator_pair_const_WasmCodePointer_u32,
        new_slot: *mut map_slot_type_WasmCodePointer_u32,
        old_slot: *mut map_slot_type_WasmCodePointer_u32,
    ) -> true_type {
        map_slot_policy_WasmCodePointer_u32::transfer_1fe8(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn transfer_723f(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type_Block_ptr_BlockPhis,
        old_slot: *mut map_slot_type_Block_ptr_BlockPhis,
    ) -> false_type {
        map_slot_policy_Block_ptr_BlockPhis::transfer_96be(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_BlockIndex_6995 {
    #[inline]
    pub unsafe fn transfer_4f4a(
        alloc_: *mut ZoneAllocator_2b35,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> false_type {
        map_slot_policy_BlockIndex_36d4::transfer_399b(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_MemoryAddress_f479 {
    #[inline]
    pub unsafe fn transfer_01de(
        alloc_: *mut ZoneAllocator_93c7,
        new_slot: *mut map_slot_type_MemoryAddress_ece3,
        old_slot: *mut map_slot_type_MemoryAddress_ece3,
    ) -> true_type {
        map_slot_policy_MemoryAddress_dd47::transfer_c5f8(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex {
    #[inline]
    pub unsafe fn transfer_0097(
        alloc_: *mut ZoneAllocator_9377,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) -> false_type {
        map_slot_policy_OpIndex_ZoneVector_OpIndex::transfer_9f46(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_BaseData {
    #[inline]
    pub unsafe fn transfer_64bb(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type_OpIndex_BaseData,
        old_slot: *mut map_slot_type_OpIndex_BaseData,
    ) -> false_type {
        map_slot_policy_OpIndex_BaseData::transfer_23a0(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_i8(
        alloc_: *mut ZoneAllocator_i8,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
    ) -> true_type {
        map_slot_policy_OpIndex_BlockIndex::transfer_ZoneAllocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_68c5(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
    ) -> true_type {
        map_slot_policy_OpIndex_BlockIndex::transfer_b19a(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_259d {
    #[inline]
    pub unsafe fn transfer_825b(
        alloc_: *mut ZoneAllocator_5e4d,
        new_slot: *mut map_slot_type_OpIndex_ca8e,
        old_slot: *mut map_slot_type_OpIndex_ca8e,
    ) -> true_type {
        map_slot_policy_OpIndex_dde6::transfer_abb3(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_2593 {
    #[inline]
    pub unsafe fn transfer_c60c(
        alloc_: *mut ZoneAllocator_9cbb,
        new_slot: *mut map_slot_type_OpIndex_10c9,
        old_slot: *mut map_slot_type_OpIndex_10c9,
    ) -> true_type {
        map_slot_policy_OpIndex_dbe4::transfer_a9e5(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_6535 {
    #[inline]
    pub unsafe fn transfer_f5cb(
        alloc_: *mut ZoneAllocator_6244,
        new_slot: *mut map_slot_type_OpIndex_167a,
        old_slot: *mut map_slot_type_OpIndex_167a,
    ) -> true_type {
        map_slot_policy_OpIndex_6225::transfer_50c9(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_Deduplicator_ptr {
    #[inline]
    pub unsafe fn transfer_733a(
        alloc_: *mut ZoneAllocator_3338,
        new_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        old_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
    ) -> true_type {
        map_slot_policy_OpIndex_Deduplicator_ptr::transfer_d6ff(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_V_String__6c52 {
    #[inline]
    pub unsafe fn transfer_4094(
        alloc_: *mut ZoneAllocator_e75c,
        new_slot: *mut map_slot_type_V_String__7626,
        old_slot: *mut map_slot_type_V_String__7626,
    ) -> false_type {
        map_slot_policy_V_String__de47::transfer_8b30(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_2bac {
    #[inline]
    pub unsafe fn transfer_1da2(
        alloc_: *mut ZoneAllocator_7189,
        new_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        old_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
    ) -> true_type {
        map_slot_policy_BasicBlock_ptr_1a18::transfer_bbaf(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn transfer_0bf9(
        alloc_: *mut ZoneAllocator_941c,
        new_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        old_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
    ) -> true_type {
        map_slot_policy_BasicBlock_ptr_MaybeSnapshot::transfer_59a4(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn transfer_fb5b(
        alloc_: *mut ZoneAllocator_5449,
        new_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
    ) -> true_type {
        map_slot_policy_BasicBlock_ptr_BasicBlock_ptr::transfer_66d8(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32 {
    #[inline]
    pub unsafe fn transfer_5e2c(
        alloc_: *mut ZoneAllocator_de54,
        new_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        old_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
    ) -> false_type {
        map_slot_policy_DeoptFrame_ptr_pair_Register_i32::transfer_f563(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_4b81 {
    #[inline]
    pub unsafe fn transfer_7357(
        alloc_: *mut ZoneAllocator_eebc,
        new_slot: *mut map_slot_type_4a2a,
        old_slot: *mut map_slot_type_4a2a,
    ) -> true_type {
        map_slot_policy_3f1d::transfer_6722(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_3027 {
    #[inline]
    pub unsafe fn transfer_6b0f(
        alloc_: *mut ZoneAllocator_1b93,
        new_slot: *mut map_slot_type_c75d,
        old_slot: *mut map_slot_type_c75d,
    ) -> true_type {
        map_slot_policy_cda9::transfer_32b7(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_3f27 {
    #[inline]
    pub unsafe fn transfer_2051(
        alloc_: *mut ZoneAllocator_2516,
        new_slot: *mut map_slot_type_a6d8,
        old_slot: *mut map_slot_type_a6d8,
    ) -> true_type {
        map_slot_policy_7e43::transfer_7925(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn transfer_63e5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        new_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        old_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
    ) -> true_type {
        map_slot_policy_NodeBase_ptr_Snapshot::transfer_489f(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_ObjectField_Key {
    #[inline]
    pub unsafe fn transfer_f951(
        alloc_: *mut ZoneAllocator_pair_const_ObjectField_Key,
        new_slot: *mut map_slot_type_ObjectField_Key,
        old_slot: *mut map_slot_type_ObjectField_Key,
    ) -> true_type {
        map_slot_policy_ObjectField_Key::transfer_0682(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Phi_ptr_04f0 {
    #[inline]
    pub unsafe fn transfer_2a0e(
        alloc_: *mut ZoneAllocator_f68d,
        new_slot: *mut map_slot_type_Phi_ptr_2336,
        old_slot: *mut map_slot_type_Phi_ptr_2336,
    ) -> true_type {
        map_slot_policy_Phi_ptr_1dad::transfer_3c98(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn transfer_6684(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        new_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        old_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
    ) -> true_type {
        map_slot_policy_Phi_ptr_Phi_ptr::transfer_28ca(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn transfer_1d1a(
        alloc_: *mut ZoneAllocator_pair_const_ValueNode_ptr_isize,
        new_slot: *mut map_slot_type_ValueNode_ptr_isize,
        old_slot: *mut map_slot_type_ValueNode_ptr_isize,
    ) -> true_type {
        map_slot_policy_ValueNode_ptr_isize::transfer_cf3f(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn transfer_9d7f(
        alloc_: *mut ZoneAllocator_40c4,
        new_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
    ) -> true_type {
        map_slot_policy_ValueNode_ptr_BasicBlock_ptr::transfer_fe02(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn transfer_59bb(
        alloc_: *mut ZoneAllocator_3672,
        new_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
    ) -> true_type {
        map_slot_policy_ValueNode_ptr_ValueNode_ptr::transfer_4c19(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_076b {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_ea21) -> *mut pair_b2d4 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_52c1 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_f3c9) -> *mut pair_1880 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_70ff {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_8f8b) -> *mut pair_e08c { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_const_AstRawString_ptr_i32,
    ) -> *mut __Cr_pair_const_AstRawString_ptr_i32_f9723 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_5feb {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_d038) -> *mut pair_895c { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_d221 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_97c2) -> *mut pair_48b0 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
    ) -> *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_41c9 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_1216) -> *mut pair_3fd4 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
    ) -> *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_BasePage_ptr_isize) -> *mut pair_const_BasePage_ptr_isize {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_i32_2a0c {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_i32_ec83) -> *mut pair_const_i32_9ae8 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_i32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_i32_HeapEntry_ptr) -> *mut pair_const_i32_HeapEntry_ptr {
        &raw mut (*slot).value
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d {
    #[inline]
    pub unsafe fn element(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_a75c9 {
        &raw mut (*slot).value
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d {
    #[inline]
    pub unsafe fn element(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_4f041 {
        &raw mut (*slot).value
    }
}

impl container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 {
    #[inline]
    pub unsafe fn element(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_11e30 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_pair_OpIndex_i32_b5c0 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_pair_OpIndex_i32_36c9) -> *mut pair_1028 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_string_HeapEntry_ptr) -> *mut pair_const_string_HeapEntry_ptr {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_u32_u32) -> *mut pair_const_u32_u32 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_u32_HeapEntry_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_u32_HeapEntry_ptr) -> *mut pair_const_u32_HeapEntry_ptr {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_u32_Snapshot) -> *mut pair_const_u32_Snapshot {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_u32_RegallocLoopInfo {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_u32_RegallocLoopInfo) -> *mut pair_const_u32_RegallocLoopInfo {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_usize_Handle_HeapNumber {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_usize_Handle_HeapNumber) -> *mut pair_const_usize_Handle_HeapNumber {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Isolate_ptr_6324 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Isolate_ptr_e1d7) -> *mut pair_49fb { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_Isolate_ptr_vector_PooledPage {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage) -> *mut pair_4984 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_MutablePage_ptr_50d0 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_MutablePage_ptr_9767) -> *mut pair_71a7 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_2488 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_2485) -> *mut pair_30cd { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_WasmCodePointer_u32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_WasmCodePointer_u32) -> *mut pair_const_WasmCodePointer_u32 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Block_ptr_BlockPhis) -> *mut pair_const_Block_ptr_BlockPhis {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_BlockIndex_6995 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_BlockIndex_f6c8) -> *mut pair_const_BlockIndex_035c {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_MemoryAddress_f479 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_MemoryAddress_ece3) -> *mut pair_af3d { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) -> *mut pair_const_OpIndex_ZoneVector_OpIndex {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_BaseData {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_OpIndex_BaseData) -> *mut __Cr_pair_const_OpIndex_BaseData_24360 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_OpIndex_BlockIndex) -> *mut pair_const_OpIndex_BlockIndex {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_259d {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_OpIndex_ca8e) -> *mut pair_const_OpIndex_22af {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_2593 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_OpIndex_10c9) -> *mut pair_const_OpIndex_0ba2 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_6535 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_OpIndex_167a) -> *mut pair_const_OpIndex_54da {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_OpIndex_Deduplicator_ptr {
    #[inline]
    pub unsafe fn element(
        slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
    ) -> *mut pair_const_OpIndex_Deduplicator_ptr {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_V_String__6c52 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_V_String__7626) -> *mut pair_const_V_String__c781 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_2bac {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_BasicBlock_ptr_f0bc) -> *mut pair_b972 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot) -> *mut pair_6e77 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr) -> *mut pair_61f4 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32) -> *mut pair_43c8 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_4b81 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_4a2a) -> *mut pair_8932 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_3027 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_c75d) -> *mut pair_a287 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_3f27 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_a6d8) -> *mut pair_d024 { &raw mut (*slot).value }
}

impl FlatHashMapPolicy_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_NodeBase_ptr_Snapshot) -> *mut pair_const_NodeBase_ptr_Snapshot {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_ObjectField_Key {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_ObjectField_Key) -> *mut pair_const_ObjectField_Key {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Phi_ptr_04f0 {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Phi_ptr_2336) -> *mut pair_const_Phi_ptr_0bc8 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_Phi_ptr_Phi_ptr) -> *mut pair_const_Phi_ptr_Phi_ptr {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_ValueNode_ptr_isize) -> *mut pair_const_ValueNode_ptr_isize {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr) -> *mut pair_36f9 {
        &raw mut (*slot).value
    }
}

impl FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr {
    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr) -> *mut pair_a4f4 {
        &raw mut (*slot).value
    }
}
