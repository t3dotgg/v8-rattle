//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::copies::lib::__utility::priority_tag::__priority_tag_1;
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
use crate::include::v8_persistent_handle::Global_Module;
use crate::lib::__utility::pair::{pair_44d5, pair_i32_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::priority_tag::__priority_tag_0;
use crate::lib::string::string;
use crate::lib::tuple::{
    __Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple, tuple_usize_ref,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::builtins::copies::lib::__utility::pair::pair_fbf1;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__utility::pair::{
    pair_2a48, pair_2ed6, pair_3a48, pair_5285, pair_545e, pair_7414, pair_9877, pair_c44d, pair_c924,
    pair_const_i32_i32, pair_const_string_i32, pair_d6ca, pair_de53, pair_e0b7, pair_ea30,
};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e, __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035,
    __Cr_tuple_i32_ref_2c637, __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_e6c8d,
    __Cr_tuple_usize_ref_70780,
};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::torque::copies::lib::__utility::pair::{pair_2a40, pair_35fc, pair_d049};
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::common::copies::lib::__utility::pair::pair_00ad;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType_usize;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_table_02c7___emplace_unique_1f7a_Lambda_792, __hash_table_02c7___emplace_unique_1f7a_Lambda_841,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792,
    __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841, __hash_table_44bf___emplace_unique_b656_Lambda_792,
    __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_841,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_841,
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792,
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_841,
    __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792,
    __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_841,
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792,
    __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_841,
    __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792,
    __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_841,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841,
    __hash_table_b095___emplace_unique_ee6b_Lambda_792, __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792,
    __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792,
    __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_841,
    __hash_table_efee___emplace_unique_c759_Lambda_792, __hash_table_efee___emplace_unique_c759_Lambda_841,
};
use crate::test_::unittests::copies::lib::__tree::{
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33,
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b,
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_01113,
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_98de3, __tree_0a7e___emplace_unique_a656_Lambda_1078,
    __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090,
    __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078,
    __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1090,
    __tree_2a69___emplace_unique_a716_Lambda_1078, __tree_2a69___emplace_unique_a716_Lambda_1090,
    __tree_36c3___emplace_unique_e714_Lambda_1078, __tree_36c3___emplace_unique_e714_Lambda_1090,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __tree_3934___insert_range_unique_04d2_Lambda_1186, __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078,
    __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1090, __tree_461a___emplace_unique_49ca_Lambda_1078,
    __tree_461a___emplace_unique_49ca_Lambda_1090, __tree_5310___emplace_unique_e345_Lambda_1078,
    __tree_5310___emplace_unique_e345_Lambda_1090, __tree_5374___emplace_unique_6ff2_Lambda_1078,
    __tree_5374___emplace_unique_6ff2_Lambda_1090,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __tree_5dee___insert_range_unique_3453_Lambda_1186, __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078, __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __tree_7d21___emplace_unique_5c52_Lambda_1078, __tree_7d21___emplace_unique_5c52_Lambda_1090,
    __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078,
    __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1090, __tree_8ae9___emplace_unique_61b6_Lambda_1078,
    __tree_8ae9___emplace_unique_61b6_Lambda_1090, __tree_8ae9___emplace_unique_e76a_Lambda_1078,
    __tree_8ae9___emplace_unique_e76a_Lambda_1090, __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078,
    __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1090,
    __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078,
    __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1090,
    __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078,
    __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1090,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090, __tree_a712___emplace_unique_0b93_Lambda_1078,
    __tree_a712___emplace_unique_0b93_Lambda_1090, __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1090, __tree_b22f___emplace_unique_3ea4_Lambda_1078,
    __tree_b22f___emplace_unique_3ea4_Lambda_1090, __tree_b22f___insert_range_unique_8460_Lambda_1186,
    __tree_b22f___insert_range_unique_8460_Lambda_1202, __tree_b4ae___emplace_unique_1a62_Lambda_1078,
    __tree_b4ae___emplace_unique_1a62_Lambda_1090, __tree_b4ae___emplace_unique_1cb6_Lambda_1078,
    __tree_b4ae___emplace_unique_1cb6_Lambda_1090, __tree_b4ae___emplace_unique_8a04_Lambda_1078,
    __tree_b4ae___emplace_unique_8a04_Lambda_1090, __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078,
    __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090, __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090, __tree_b4ae___insert_range_unique_fe8b_Lambda_1186,
    __tree_b4ae___insert_range_unique_fe8b_Lambda_1202, __tree_b927___emplace_unique_0cba_Lambda_1078,
    __tree_b927___emplace_unique_0cba_Lambda_1090, __tree_b927___emplace_unique_d65e_Lambda_1078,
    __tree_b927___emplace_unique_d65e_Lambda_1090, __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078,
    __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1090, __tree_c869___emplace_unique_4cf5_Lambda_1078,
    __tree_c869___emplace_unique_4cf5_Lambda_1090, __tree_c869___emplace_unique_c107_Lambda_1078,
    __tree_c869___emplace_unique_c107_Lambda_1090, __tree_cd45___emplace_unique_09e0_Lambda_1078,
    __tree_cd45___emplace_unique_09e0_Lambda_1090, __tree_cd45___emplace_unique_7b15_Lambda_1078,
    __tree_cd45___emplace_unique_7b15_Lambda_1090, __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    __tree_dc5d___emplace_unique_fca6_Lambda_1090, __tree_dd3b___emplace_unique_2381_Lambda_1078,
    __tree_dd3b___emplace_unique_2381_Lambda_1090, __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090,
    __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078,
    __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1090, __tree_e42e___emplace_unique_7945_Lambda_1078,
    __tree_e42e___emplace_unique_7945_Lambda_1090, __tree_e42e___emplace_unique_b86e_Lambda_1078,
    __tree_e42e___emplace_unique_b86e_Lambda_1090, __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090, __tree_eda1___emplace_unique_963e_Lambda_1078,
    __tree_eda1___emplace_unique_963e_Lambda_1090,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
    __tree_f332___emplace_unique_9422_Lambda_1078, __tree_f332___emplace_unique_9422_Lambda_1090,
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090,
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078,
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090,
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090,
    __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186,
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202,
    __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090,
    __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090,
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090,
    __tree_string_0721___emplace_unique_string_Lambda_1078, __tree_string_0721___emplace_unique_string_Lambda_1090,
    __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    __tree_string_0721___insert_range_unique_402a_Lambda_1202,
    __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078,
    __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090,
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186,
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202,
    __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090,
    __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078,
    __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1090,
    __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186,
    __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1202,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0754, pair_120e, pair_17d8, pair_1af8, pair_1b60, pair_1d2b, pair_20da, pair_229f, pair_35f9, pair_39a9,
    pair_4589, pair_4865, pair_4c66, pair_4d57, pair_50ce, pair_562a, pair_56a3, pair_5888, pair_58df, pair_6492,
    pair_64f5, pair_6851, pair_693d, pair_6bc6, pair_715f, pair_7248, pair_7709, pair_7ff3, pair_83a4, pair_88e2,
    pair_8b38, pair_8e9a, pair_91cd, pair_998d, pair_9a0b, pair_9dbd, pair_adc8, pair_b786, pair_bae7, pair_c9ff,
    pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4, pair_const_i32_Block_ptr,
    pair_const_i32_MoveOnlyType_i32, pair_const_string_CapturedOperation, pair_const_usize_MoveOnlyType_usize,
    pair_const_usize_string, pair_d25f, pair_d47a, pair_d4c4, pair_d6c9, pair_d9e5, pair_dbf7, pair_e23f, pair_e928,
    pair_eff8, pair_fc8c, pair_i32_Constant, pair_i8_ptr_bool, pair_string_CanonicalTypeIndex, pair_string_Value,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_AllocatedOperand, vector_ConstantOperand};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_Key_ref, get_0_MachineRepresentation_ref, get_0_ShuffleKey_ref, get_0_Type_ref, get_0_UseCounterFeature_ref,
    tuple_Key_ref, tuple_MachineRepresentation_ref, tuple_ShuffleKey_ref, tuple_Type_ref, tuple_UseCounterFeature_ref,
};
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::re2::src::re2::regexp::RuneRange;

pub unsafe fn __try_key_extraction_impl_string_deec(
    p1: __priority_tag_0,
    p2: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __without_key: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841,
    __args: *mut pair_i8_ptr_bool,
) -> pair_35fc {
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841::call(&raw const __without_key, __args)
}

pub unsafe fn __try_key_extraction_impl_string_fe9d(
    p1: __priority_tag_0,
    p2: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __without_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __args: *mut *const i8,
    __args_5: *mut *mut rt::c_void,
) -> pair_b786 {
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841::call(
        &raw const __without_key,
        __args,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_impl_const_i8_ptr_780f(
    p1: __priority_tag_1,
    __with_key: __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792,
    p3: __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_841,
    __arg: *mut *const i8,
) -> pair_4c66 {
    __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_6b99(
    p1: __priority_tag_1,
    __with_key: __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078,
    p3: __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1090,
    __arg: *const *const CopyAssignable,
) -> pair_83a4 {
    __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_653d(
    p1: __priority_tag_1,
    __with_key: __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792,
    p3: __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_841,
    __arg: *mut *const HeapEntry,
) -> pair_50ce {
    __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_aa49(
    p1: __priority_tag_1,
    __with_key: __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078,
    p3: __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1090,
    __arg: *const *const MoveAssignable,
) -> pair_17d8 {
    __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_8edb(
    p1: __priority_tag_1,
    __with_key: __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078,
    p3: __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1090,
    __arg: *const *const NotAssignable,
) -> pair_58df {
    __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_BasePage_ptr_7674(
    p1: __priority_tag_1,
    __with_key: __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078,
    p3: __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1090,
    __arg: *const *mut BasePage,
) -> pair_5888 {
    __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_f64_fb6a(
    p1: __priority_tag_1,
    __with_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    p3: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090,
    __arg: *const f64,
) -> pair_9dbd {
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_f32_424d(
    p1: __priority_tag_1,
    __with_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    p3: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
    __arg: *const f32,
) -> pair_fc8c {
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_5710(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    p3: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090,
    __arg: *const i32,
) -> pair_de53 {
    __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_5bd7(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    p3: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __arg: *mut i32,
) -> pair_de53 {
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_5c50(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    p3: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __arg: *mut i32,
) -> pair_de53 {
    __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_void_Lambda_Lambda_i32_ref_0(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186,
    p3: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202,
    __arg: *const i32,
) {
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186::call(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_i64_3baf(
    p1: __priority_tag_1,
    __with_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    p3: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090,
    __arg: *const i64,
) -> pair_35f9 {
    __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_isize_33dc(
    p1: __priority_tag_1,
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    p3: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090,
    __arg: *const isize,
) -> pair_7248 {
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_isize_d535(
    p1: __priority_tag_1,
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    p3: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __arg: *mut isize,
) -> pair_7248 {
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_RuneRange_0b5d(
    p1: __priority_tag_1,
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    p3: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __arg: *const RuneRange,
) -> pair_8e9a {
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_RuneRange_bad6(
    p1: __priority_tag_1,
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    p3: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __arg: *mut RuneRange,
) -> pair_8e9a {
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i16_c4bd(
    p1: __priority_tag_1,
    __with_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    p3: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090,
    __arg: *const i16,
) -> pair_bae7 {
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i8_c465(
    p1: __priority_tag_1,
    __with_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    p3: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090,
    __arg: *const i8,
) -> pair_4865 {
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_3501(
    p1: __priority_tag_1,
    __with_key: __tree_string_0721___emplace_unique_string_Lambda_1078,
    p3: __tree_string_0721___emplace_unique_string_Lambda_1090,
    __arg: *mut string,
) -> pair_44d5 {
    __tree_string_0721___emplace_unique_string_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_void_b589(
    p1: __priority_tag_1,
    __with_key: __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    p3: __tree_string_0721___insert_range_unique_402a_Lambda_1202,
    __arg: *const string,
) {
    __tree_string_0721___insert_range_unique_402a_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_u8_9ab6(
    p1: __priority_tag_1,
    __with_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    p3: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090,
    __arg: *const u8,
) -> pair_d9e5 {
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_e010(
    p1: __priority_tag_1,
    __with_key: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078,
    p3: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090,
    __arg: *mut u32,
) -> pair_7414 {
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u64_3917(
    p1: __priority_tag_1,
    __with_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    p3: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090,
    __arg: *const u64,
) -> pair_1b60 {
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_34d0(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    p3: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __arg: *mut usize,
) -> pair_9877 {
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_57cb(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    p3: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090,
    __arg: *mut usize,
) -> pair_9877 {
    __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_void_93d6(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186,
    p3: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202,
    __arg: *const usize,
) {
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186::call(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_u16_a5ba(
    p1: __priority_tag_1,
    __with_key: __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078,
    p3: __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090,
    __arg: *const u16,
) -> pair_64f5 {
    __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_AddressRegion_026a(
    p1: __priority_tag_1,
    __with_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    p3: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __arg: *const AddressRegion,
) {
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_InlineCacheState_ec53(
    p1: __priority_tag_1,
    __with_key: __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792,
    p3: __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_841,
    __arg: *const InlineCacheState,
) -> pair_56a3 {
    __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_NormalPage_ptr_36bd(
    p1: __priority_tag_1,
    __with_key: __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078,
    p3: __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1090,
    __arg: *mut *mut NormalPage,
) -> pair_1af8 {
    __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_e385(
    p1: __priority_tag_1,
    __with_key: __tree_3934___insert_range_unique_04d2_Lambda_1186,
    p3: __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __arg: *const PositionTableEntry,
) {
    __tree_3934___insert_range_unique_04d2_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_Tagged_Smi_6d67(
    p1: __priority_tag_1,
    __with_key: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    p3: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090,
    __arg: *mut Tagged_Smi,
) -> pair_120e {
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_4946(
    p1: __priority_tag_1,
    __with_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    p3: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __arg: *const InstructionOperand,
) -> pair_5285 {
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_OpIndex_7360(
    p1: __priority_tag_1,
    __with_key: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    p3: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841,
    __arg: *const OpIndex,
) -> pair_e0b7 {
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_OpIndex_08ec(
    p1: __priority_tag_1,
    __with_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    p3: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __arg: *const OpIndex,
) -> pair_3a48 {
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_OpIndex_void_0afe(
    p1: __priority_tag_1,
    __with_key: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    p3: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202,
    __arg: *const OpIndex,
) {
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_NodeType_df3b(
    p1: __priority_tag_1,
    __with_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    p3: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __arg: *const NodeType,
) -> pair_6492 {
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Node_ptr_c98c(
    p1: __priority_tag_1,
    __with_key: __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078,
    p3: __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1090,
    __arg: *const *mut Node,
) -> pair_eff8 {
    __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_7052(
    p1: __priority_tag_1,
    __with_key: __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792,
    p3: __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __arg: *mut *mut MockPlatform_MockJobHandle,
) -> pair_6851 {
    __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_a0b9(
    p1: __priority_tag_1,
    __with_key: __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792,
    p3: __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __arg: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> pair_dbf7 {
    __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_03e6(
    p1: __priority_tag_1,
    __with_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    p3: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __arg: *const CanonicalTypeIndex,
) -> pair_88e2 {
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_void_ptr_e9dc(
    p1: __priority_tag_1,
    __with_key: __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078,
    p3: __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1090,
    __arg: *mut *mut rt::c_void,
) -> pair_c44d {
    __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_void_ptr_void_8f19(
    p1: __priority_tag_1,
    __with_key: __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186,
    p3: __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1202,
    __arg: *const *mut rt::c_void,
) {
    __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_i32_c236(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_841,
    __arg: *const pair_const_i32_i32,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_d261(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792,
    p3: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_841,
    __arg: *const pair_i32_i32,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_0e79(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_841,
    __arg: *mut pair_const_i32_i32,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6383(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792,
    p3: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_841,
    __arg: *mut pair_i32_i32,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_c6f5(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090,
    __arg: *mut pair_const_i32_i32,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_1ffd(
    p1: __priority_tag_1,
    __with_key: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    p3: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090,
    __arg: *mut pair_const_i32_MoveOnlyType_i32,
) -> pair_e23f {
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_1e5d(
    p1: __priority_tag_1,
    __with_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    p3: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090,
    __arg: *mut pair_i32_Constant,
) -> pair_d4c4 {
    __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_8b0b(
    p1: __priority_tag_1,
    __with_key: __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078,
    p3: __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1090,
    __arg: *mut pair_const_i32_Block_ptr,
) -> pair_d6c9 {
    __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_void_Lambda_a00e(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___insert_range_unique_fe8b_Lambda_1186,
    p3: __tree_b4ae___insert_range_unique_fe8b_Lambda_1202,
    __arg: *const pair_const_i32_i32,
) {
    __tree_b4ae___insert_range_unique_fe8b_Lambda_1186::call(&raw const __with_key, &raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_string_565c(
    p1: __priority_tag_1,
    __with_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    p3: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __arg: *mut pair_const_string_i32,
) -> pair_ea30 {
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_65be(
    p1: __priority_tag_1,
    __with_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    p3: __tree_adff___emplace_unique_pair_string_Value_Lambda_1090,
    __arg: *mut pair_string_Value,
) -> pair_4d57 {
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_033d(
    p1: __priority_tag_1,
    __with_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    p3: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __arg: *mut pair_string_Value,
) -> pair_4d57 {
    __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_eda3(
    p1: __priority_tag_1,
    __with_key: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    p3: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090,
    __arg: *mut pair_const_string_i32,
) -> pair_fbf1 {
    __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_9e40(
    p1: __priority_tag_1,
    __with_key: __tree_e42e___emplace_unique_b86e_Lambda_1078,
    p3: __tree_e42e___emplace_unique_b86e_Lambda_1090,
    __arg: *mut pair_const_string_CapturedOperation,
) -> pair_20da {
    __tree_e42e___emplace_unique_b86e_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_d7a4(
    p1: __priority_tag_1,
    __with_key: __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078,
    p3: __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1090,
    __arg: *mut pair_string_CanonicalTypeIndex,
) -> pair_715f {
    __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_8d18(
    p1: __priority_tag_1,
    __with_key: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    p3: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841,
    __arg: *mut pair_const_usize_string,
) -> pair_229f {
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_d464(
    p1: __priority_tag_1,
    __with_key: __tree_36c3___emplace_unique_e714_Lambda_1078,
    p3: __tree_36c3___emplace_unique_e714_Lambda_1090,
    __arg: *mut pair_const_usize_MoveOnlyType_usize,
) -> pair_7709 {
    __tree_36c3___emplace_unique_e714_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_dfdc(
    p1: __priority_tag_1,
    __with_key: __tree_5dee___insert_range_unique_3453_Lambda_1186,
    p3: __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __arg: *const pair_const_MachineRepresentation_i32,
) {
    __tree_5dee___insert_range_unique_3453_Lambda_1186::call(&raw const __with_key, &raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_592d(
    p1: __priority_tag_1,
    __with_key: __tree_eda1___emplace_unique_963e_Lambda_1078,
    p3: __tree_eda1___emplace_unique_963e_Lambda_1090,
    __arg: *mut pair_998d,
) -> pair_91cd {
    __tree_eda1___emplace_unique_963e_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_ShuffleKey_void_f6b1(
    p1: __priority_tag_1,
    __with_key: __tree_b22f___insert_range_unique_8460_Lambda_1186,
    p3: __tree_b22f___insert_range_unique_8460_Lambda_1202,
    __arg: *const pair_const_ShuffleKey_6bb4,
) {
    __tree_b22f___insert_range_unique_8460_Lambda_1186::call(&raw const __with_key, &raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_i32_57ae(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __arg1: *const i32,
    __arg2: *const i32,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_03c1(
    p1: __priority_tag_1,
    __with_key: __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    p3: __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __arg1: *const i32,
    __arg2: *const i32,
) -> pair_d6ca {
    __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_56c2(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090,
    __arg1: *mut i32,
    __arg2: *mut i32,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_870f(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33,
    p3: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_01113,
    __arg1: *const i32,
    __arg2: *const u32,
) -> pair_00ad {
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_870d(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b,
    p3: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_98de3,
    __arg1: *mut i32,
    __arg2: *mut u32,
) -> pair_00ad {
    __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_7025(
    p1: __priority_tag_1,
    __with_key: __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    p3: __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __arg1: *mut string,
    __arg2: *mut usize,
) -> pair_d049 {
    __hash_table_9907___emplace_unique_string_usize_Lambda_792::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_4e4a(
    p1: __priority_tag_1,
    __with_key: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078,
    p3: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090,
    __arg1: *const string,
    __arg2: *mut ModuleGraphTest_ExportSnapshot,
) -> pair_e928 {
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_8da9(
    p1: __priority_tag_1,
    __with_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    p3: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut Global_Module,
) -> pair_693d {
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_8aa9(
    p1: __priority_tag_1,
    __with_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    p3: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __arg1: *mut usize,
    __arg2: *mut MoveOnlyType_usize,
) -> pair_7709 {
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_8f35(
    p1: __priority_tag_1,
    __with_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    p3: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __arg1: *mut MachineRepresentation,
    __arg2: *const i32,
) -> pair_8b38 {
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_a5e8(
    p1: __priority_tag_1,
    __with_key: __tree_c869___emplace_unique_4cf5_Lambda_1078,
    p3: __tree_c869___emplace_unique_4cf5_Lambda_1090,
    __arg1: *mut MachineRepresentation,
    __arg2: *mut vector_AllocatedOperand,
) -> pair_d25f {
    __tree_c869___emplace_unique_4cf5_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_ad43(
    p1: __priority_tag_1,
    __with_key: __tree_8ae9___emplace_unique_61b6_Lambda_1078,
    p3: __tree_8ae9___emplace_unique_61b6_Lambda_1090,
    __arg1: *mut MachineRepresentation,
    __arg2: *mut vector_ConstantOperand,
) -> pair_9a0b {
    __tree_8ae9___emplace_unique_61b6_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_7238(
    p1: __priority_tag_1,
    __with_key: __hash_table_efee___emplace_unique_c759_Lambda_792,
    p3: __hash_table_efee___emplace_unique_c759_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_7cb02,
    __tuple2: *mut tuple,
) -> pair_545e {
    __hash_table_efee___emplace_unique_c759_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_73bf(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_1a62_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_1a62_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_1a62_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_0854(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_8a04_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_8a04_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut __Cr_tuple_i32_ref_2c637,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_8a04_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6c83(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_1cb6_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_1cb6_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_7cb02,
    __tuple2: *mut __Cr_tuple_i32_ref_42602,
) -> pair_d6ca {
    __tree_b4ae___emplace_unique_1cb6_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_632b(
    p1: __priority_tag_1,
    __with_key: __tree_b927___emplace_unique_d65e_Lambda_1078,
    p3: __tree_b927___emplace_unique_d65e_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_4589 {
    __tree_b927___emplace_unique_d65e_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6037(
    p1: __priority_tag_1,
    __with_key: __tree_b927___emplace_unique_0cba_Lambda_1078,
    p3: __tree_b927___emplace_unique_0cba_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_7cb02,
    __tuple2: *mut tuple,
) -> pair_4589 {
    __tree_b927___emplace_unique_0cba_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_a210(
    p1: __priority_tag_1,
    __with_key: __tree_0a7e___emplace_unique_a656_Lambda_1078,
    p3: __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_e23f {
    __tree_0a7e___emplace_unique_a656_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_2c6f(
    p1: __priority_tag_1,
    __with_key: __tree_5374___emplace_unique_6ff2_Lambda_1078,
    p3: __tree_5374___emplace_unique_6ff2_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_562a {
    __tree_5374___emplace_unique_6ff2_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_30ea(
    p1: __priority_tag_1,
    __with_key: __tree_7d21___emplace_unique_5c52_Lambda_1078,
    p3: __tree_7d21___emplace_unique_5c52_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_d6c9 {
    __tree_7d21___emplace_unique_5c52_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_5e50(
    p1: __priority_tag_1,
    __with_key: __hash_table_b095___emplace_unique_ee6b_Lambda_792,
    p3: __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_0754 {
    __hash_table_b095___emplace_unique_ee6b_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_de51(
    p1: __priority_tag_1,
    __with_key: __tree_dd3b___emplace_unique_2381_Lambda_1078,
    p3: __tree_dd3b___emplace_unique_2381_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_fbf1 {
    __tree_dd3b___emplace_unique_2381_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_9fd6(
    p1: __priority_tag_1,
    __with_key: __tree_a712___emplace_unique_0b93_Lambda_1078,
    p3: __tree_a712___emplace_unique_0b93_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_6bc6 {
    __tree_a712___emplace_unique_0b93_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_c725(
    p1: __priority_tag_1,
    __with_key: __tree_f332___emplace_unique_9422_Lambda_1078,
    p3: __tree_f332___emplace_unique_9422_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_c9ff {
    __tree_f332___emplace_unique_9422_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_69c4(
    p1: __priority_tag_1,
    __with_key: __tree_e42e___emplace_unique_7945_Lambda_1078,
    p3: __tree_e42e___emplace_unique_7945_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_20da {
    __tree_e42e___emplace_unique_7945_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_da8b(
    p1: __priority_tag_1,
    __with_key: __tree_5310___emplace_unique_e345_Lambda_1078,
    p3: __tree_5310___emplace_unique_e345_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_2a40 {
    __tree_5310___emplace_unique_e345_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_0e89(
    p1: __priority_tag_1,
    __with_key: __hash_table_44bf___emplace_unique_b656_Lambda_792,
    p3: __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_u32_ref_e6c8d,
    __tuple2: *mut tuple,
) -> pair_2a48 {
    __hash_table_44bf___emplace_unique_b656_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_105e(
    p1: __priority_tag_1,
    __with_key: __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    p3: __tree_dc5d___emplace_unique_fca6_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_u32_ref_e6c8d,
    __tuple2: *mut tuple,
) -> pair_c924 {
    __tree_dc5d___emplace_unique_fca6_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_d27c(
    p1: __priority_tag_1,
    __with_key: __tree_cd45___emplace_unique_7b15_Lambda_1078,
    p3: __tree_cd45___emplace_unique_7b15_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_usize_ref,
    __tuple2: *mut tuple,
) -> pair_39a9 {
    __tree_cd45___emplace_unique_7b15_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_bd2f(
    p1: __priority_tag_1,
    __with_key: __tree_cd45___emplace_unique_09e0_Lambda_1078,
    p3: __tree_cd45___emplace_unique_09e0_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_usize_ref_70780,
    __tuple2: *mut tuple,
) -> pair_39a9 {
    __tree_cd45___emplace_unique_09e0_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_ded9(
    p1: __priority_tag_1,
    __with_key: __tree_461a___emplace_unique_49ca_Lambda_1078,
    p3: __tree_461a___emplace_unique_49ca_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_UseCounterFeature_ref,
    __tuple2: *mut tuple,
) -> pair_d47a {
    __tree_461a___emplace_unique_49ca_Lambda_1078::call(
        &raw const __with_key,
        get_0_UseCounterFeature_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_e013(
    p1: __priority_tag_1,
    __with_key: __tree_c869___emplace_unique_c107_Lambda_1078,
    p3: __tree_c869___emplace_unique_c107_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_MachineRepresentation_ref,
    __tuple2: *mut tuple,
) -> pair_d25f {
    __tree_c869___emplace_unique_c107_Lambda_1078::call(
        &raw const __with_key,
        get_0_MachineRepresentation_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_1f2e(
    p1: __priority_tag_1,
    __with_key: __tree_8ae9___emplace_unique_e76a_Lambda_1078,
    p3: __tree_8ae9___emplace_unique_e76a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_MachineRepresentation_ref,
    __tuple2: *mut tuple,
) -> pair_9a0b {
    __tree_8ae9___emplace_unique_e76a_Lambda_1078::call(
        &raw const __with_key,
        get_0_MachineRepresentation_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_Type_1a92(
    p1: __priority_tag_1,
    __with_key: __hash_table_02c7___emplace_unique_1f7a_Lambda_792,
    p3: __hash_table_02c7___emplace_unique_1f7a_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_Type_ref,
    __tuple2: *mut tuple,
) -> pair_7ff3 {
    __hash_table_02c7___emplace_unique_1f7a_Lambda_792::call(
        &raw const __with_key,
        get_0_Type_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_Key_cccf(
    p1: __priority_tag_1,
    __with_key: __tree_2a69___emplace_unique_a716_Lambda_1078,
    p3: __tree_2a69___emplace_unique_a716_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_Key_ref,
    __tuple2: *mut tuple,
) -> pair_1d2b {
    __tree_2a69___emplace_unique_a716_Lambda_1078::call(
        &raw const __with_key,
        get_0_Key_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_ShuffleKey_cbea(
    p1: __priority_tag_1,
    __with_key: __tree_b22f___emplace_unique_3ea4_Lambda_1078,
    p3: __tree_b22f___emplace_unique_3ea4_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_ShuffleKey_ref,
    __tuple2: *mut tuple,
) -> pair_adc8 {
    __tree_b22f___emplace_unique_3ea4_Lambda_1078::call(
        &raw const __with_key,
        get_0_ShuffleKey_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

// This function tries extracting the given _KeyT from _Args...
// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
//
// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_const_i8_ptr_86ef(
    __with_key: __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_792,
    __without_key: __hash_table_const_i8_ptr_b7fa___emplace_unique_const_i8_ptr_Lambda_841,
    __args: *mut *const i8,
) -> pair_4c66 {
    __try_key_extraction_impl_const_i8_ptr_780f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_a466(
    __with_key: __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078,
    __without_key: __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1090,
    __args: *const *const CopyAssignable,
) -> pair_83a4 {
    __try_key_extraction_impl_6b99(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_daeb(
    __with_key: __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_792,
    __without_key: __hash_table_92d1___emplace_unique_const_HeapEntry_ptr_Lambda_841,
    __args: *mut *const HeapEntry,
) -> pair_50ce {
    __try_key_extraction_impl_653d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_ce69(
    __with_key: __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078,
    __without_key: __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1090,
    __args: *const *const MoveAssignable,
) -> pair_17d8 {
    __try_key_extraction_impl_aa49(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_ae7d(
    __with_key: __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078,
    __without_key: __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1090,
    __args: *const *const NotAssignable,
) -> pair_58df {
    __try_key_extraction_impl_8edb(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_BasePage_ptr_f04a(
    __with_key: __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078,
    __without_key: __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1090,
    __args: *const *mut BasePage,
) -> pair_5888 {
    __try_key_extraction_impl_BasePage_ptr_7674(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f64_Lambda_Lambda_f64_ref(
    __with_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    __without_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090,
    __args: *const f64,
) -> pair_9dbd {
    __try_key_extraction_impl_f64_fb6a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f32_Lambda_Lambda_f32_ref(
    __with_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    __without_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
    __args: *const f32,
) -> pair_fc8c {
    __try_key_extraction_impl_f32_424d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_11f3(
    __with_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_792,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda_841,
    __args: *const pair_const_i32_i32,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_c236(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_27a8(
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_792,
    __without_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda_841,
    __args: *const pair_i32_i32,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_d261(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_f80f(
    __with_key: __hash_table_efee___emplace_unique_c759_Lambda_792,
    __without_key: __hash_table_efee___emplace_unique_c759_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_7cb02,
    __args_5: *mut tuple,
) -> pair_545e {
    __try_key_extraction_impl_i32_7238(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_969f(
    __with_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_792,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda_841,
    __args: *mut pair_const_i32_i32,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_0e79(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32(
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_792,
    __without_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda_841,
    __args: *mut pair_i32_i32,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_6383(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_0905(
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __args: *const i32,
    __args_4: *const i32,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_57ae(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_i32_Lambda_c6de(
    __with_key: __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    __without_key: __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __args: *const i32,
    __args_4: *const i32,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_03c1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_i32_Lambda_df0a(
    __with_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33,
    __without_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_01113,
    __args: *const i32,
    __args_4: *const u32,
) -> pair_00ad {
    __try_key_extraction_impl_i32_870f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587(
    __with_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    __without_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090,
    __args: *const i32,
) -> pair_de53 {
    __try_key_extraction_impl_i32_5710(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_71a1(
    __with_key: __tree_7d21___emplace_unique_5c52_Lambda_1078,
    __without_key: __tree_7d21___emplace_unique_5c52_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_d6c9 {
    __try_key_extraction_impl_i32_30ea(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_2e2f(
    __with_key: __tree_b927___emplace_unique_d65e_Lambda_1078,
    __without_key: __tree_b927___emplace_unique_d65e_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_4589 {
    __try_key_extraction_impl_i32_632b(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_e7c4(
    __with_key: __tree_5374___emplace_unique_6ff2_Lambda_1078,
    __without_key: __tree_5374___emplace_unique_6ff2_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_562a {
    __try_key_extraction_impl_i32_2c6f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_8e8d(
    __with_key: __tree_0a7e___emplace_unique_a656_Lambda_1078,
    __without_key: __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_e23f {
    __try_key_extraction_impl_i32_a210(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_817a(
    __with_key: __tree_b4ae___emplace_unique_1a62_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_1a62_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_73bf(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_52fc(
    __with_key: __tree_b4ae___emplace_unique_8a04_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_8a04_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut __Cr_tuple_i32_ref_2c637,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_0854(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_1767(
    __with_key: __tree_b927___emplace_unique_0cba_Lambda_1078,
    __without_key: __tree_b927___emplace_unique_0cba_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_7cb02,
    __args_5: *mut tuple,
) -> pair_4589 {
    __try_key_extraction_impl_i32_6037(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_99a6(
    __with_key: __tree_b4ae___emplace_unique_1cb6_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_1cb6_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_7cb02,
    __args_5: *mut __Cr_tuple_i32_ref_42602,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_6c83(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_Lambda_i32_ref_i32(
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090,
    __args: *mut i32,
    __args_4: *mut i32,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_56c2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_i32_Lambda_c772(
    __with_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b,
    __without_key: __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_98de3,
    __args: *mut i32,
    __args_4: *mut u32,
) -> pair_00ad {
    __try_key_extraction_impl_i32_870d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915(
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    __without_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __args: *mut i32,
) -> pair_de53 {
    __try_key_extraction_impl_i32_5bd7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_eb12(
    __with_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090,
    __args: *mut pair_const_i32_i32,
) -> pair_d6ca {
    __try_key_extraction_impl_i32_c6f5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_331e(
    __with_key: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    __without_key: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> pair_e23f {
    __try_key_extraction_impl_i32_1ffd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_0fb2(
    __with_key: __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078,
    __without_key: __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1090,
    __args: *mut pair_const_i32_Block_ptr,
) -> pair_d6c9 {
    __try_key_extraction_impl_i32_8b0b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_3a27(
    __with_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    __without_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090,
    __args: *mut pair_i32_Constant,
) -> pair_d4c4 {
    __try_key_extraction_impl_i32_1e5d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29(
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    __without_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __args: *mut i32,
) -> pair_de53 {
    __try_key_extraction_impl_i32_5c50(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_72756(
    __with_key: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186,
    __without_key: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202,
    __args: *const i32,
) {
    __try_key_extraction_impl_i32_void_Lambda_Lambda_i32_ref_0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_i32_Lambda_1467(
    __with_key: __tree_b4ae___insert_range_unique_fe8b_Lambda_1186,
    __without_key: __tree_b4ae___insert_range_unique_fe8b_Lambda_1202,
    __args: *const pair_const_i32_i32,
) {
    __try_key_extraction_impl_i32_void_Lambda_a00e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_i64_Lambda_Lambda_i64_ref(
    __with_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    __without_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090,
    __args: *const i64,
) -> pair_35f9 {
    __try_key_extraction_impl_i64_3baf(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize_ref(
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    __without_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090,
    __args: *const isize,
) -> pair_7248 {
    __try_key_extraction_impl_isize_33dc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize(
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    __without_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __args: *mut isize,
) -> pair_7248 {
    __try_key_extraction_impl_isize_d535(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_RuneRange_Lambda_2355(
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    __without_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __args: *const RuneRange,
) -> pair_8e9a {
    __try_key_extraction_impl_RuneRange_0b5d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_RuneRange_Lambda_af6b(
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    __without_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __args: *mut RuneRange,
) -> pair_8e9a {
    __try_key_extraction_impl_RuneRange_bad6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i16_Lambda_Lambda_i16_ref(
    __with_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    __without_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090,
    __args: *const i16,
) -> pair_bae7 {
    __try_key_extraction_impl_i16_c4bd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i8_Lambda_Lambda_i8_ref(
    __with_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    __without_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090,
    __args: *const i8,
) -> pair_4865 {
    __try_key_extraction_impl_i8_c465(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_db8c(
    __with_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __without_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __args: *mut *const i8,
    __args_4: *mut *mut rt::c_void,
) -> pair_b786 {
    __try_key_extraction_impl_string_fe9d(
        *(&mut rt::zeroed!(__priority_tag_1) as *mut __priority_tag_1 as *mut __priority_tag_0),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_38de(
    __with_key: __hash_table_b095___emplace_unique_ee6b_Lambda_792,
    __without_key: __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_0754 {
    __try_key_extraction_impl_string_5e50(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_25f2(
    __with_key: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __without_key: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841,
    __args: *mut pair_i8_ptr_bool,
) -> pair_35fc {
    __try_key_extraction_impl_string_deec(
        *(&mut rt::zeroed!(__priority_tag_1) as *mut __priority_tag_1 as *mut __priority_tag_0),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_0722(
    __with_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    __without_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __args: *mut pair_const_string_i32,
) -> pair_ea30 {
    __try_key_extraction_impl_string_565c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_071b(
    __with_key: __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    __without_key: __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __args: *mut string,
    __args_4: *mut usize,
) -> pair_d049 {
    __try_key_extraction_impl_string_7025(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_8728(
    __with_key: __tree_e42e___emplace_unique_7945_Lambda_1078,
    __without_key: __tree_e42e___emplace_unique_7945_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_20da {
    __try_key_extraction_impl_string_69c4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c816(
    __with_key: __tree_a712___emplace_unique_0b93_Lambda_1078,
    __without_key: __tree_a712___emplace_unique_0b93_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_6bc6 {
    __try_key_extraction_impl_string_9fd6(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_4423(
    __with_key: __tree_5310___emplace_unique_e345_Lambda_1078,
    __without_key: __tree_5310___emplace_unique_e345_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_2a40 {
    __try_key_extraction_impl_string_da8b(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_697c(
    __with_key: __tree_dd3b___emplace_unique_2381_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_2381_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_fbf1 {
    __try_key_extraction_impl_string_de51(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c114(
    __with_key: __tree_f332___emplace_unique_9422_Lambda_1078,
    __without_key: __tree_f332___emplace_unique_9422_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_c9ff {
    __try_key_extraction_impl_string_c725(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_d307(
    __with_key: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078,
    __without_key: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090,
    __args: *const string,
    __args_4: *mut ModuleGraphTest_ExportSnapshot,
) -> pair_e928 {
    __try_key_extraction_impl_string_4e4a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_ecb6(
    __with_key: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090,
    __args: *mut pair_const_string_i32,
) -> pair_fbf1 {
    __try_key_extraction_impl_string_eda3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_c857(
    __with_key: __tree_e42e___emplace_unique_b86e_Lambda_1078,
    __without_key: __tree_e42e___emplace_unique_b86e_Lambda_1090,
    __args: *mut pair_const_string_CapturedOperation,
) -> pair_20da {
    __try_key_extraction_impl_string_9e40(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_1745(
    __with_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    __without_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1090,
    __args: *mut pair_string_Value,
) -> pair_4d57 {
    __try_key_extraction_impl_string_65be(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_dbf5(
    __with_key: __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078,
    __without_key: __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1090,
    __args: *mut pair_string_CanonicalTypeIndex,
) -> pair_715f {
    __try_key_extraction_impl_string_d7a4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_e0cd(
    __with_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    __without_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090,
    __args: *mut string,
    __args_4: *mut Global_Module,
) -> pair_693d {
    __try_key_extraction_impl_string_8da9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string(
    __with_key: __tree_string_0721___emplace_unique_string_Lambda_1078,
    __without_key: __tree_string_0721___emplace_unique_string_Lambda_1090,
    __args: *mut string,
) -> pair_44d5 {
    __try_key_extraction_impl_string_3501(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_2160(
    __with_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    __without_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __args: *mut pair_string_Value,
) -> pair_4d57 {
    __try_key_extraction_impl_string_033d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string_ref(
    __with_key: __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    __without_key: __tree_string_0721___insert_range_unique_402a_Lambda_1202,
    __args: *const string,
) {
    __try_key_extraction_impl_string_void_b589(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_u8_Lambda_Lambda_u8_ref(
    __with_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    __without_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090,
    __args: *const u8,
) -> pair_d9e5 {
    __try_key_extraction_impl_u8_9ab6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u32_Lambda_b117(
    __with_key: __hash_table_44bf___emplace_unique_b656_Lambda_792,
    __without_key: __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_e6c8d,
    __args_5: *mut tuple,
) -> pair_2a48 {
    __try_key_extraction_impl_u32_0e89(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_e30d(
    __with_key: __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    __without_key: __tree_dc5d___emplace_unique_fca6_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_e6c8d,
    __args_5: *mut tuple,
) -> pair_c924 {
    __try_key_extraction_impl_u32_105e(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_Lambda_u32(
    __with_key: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078,
    __without_key: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090,
    __args: *mut u32,
) -> pair_7414 {
    __try_key_extraction_impl_u32_e010(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u64_Lambda_Lambda_u64_ref(
    __with_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    __without_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090,
    __args: *const u64,
) -> pair_1b60 {
    __try_key_extraction_impl_u64_3917(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_390f(
    __with_key: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    __without_key: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841,
    __args: *mut pair_const_usize_string,
) -> pair_229f {
    __try_key_extraction_impl_usize_8d18(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_8056(
    __with_key: __tree_cd45___emplace_unique_7b15_Lambda_1078,
    __without_key: __tree_cd45___emplace_unique_7b15_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_usize_ref,
    __args_5: *mut tuple,
) -> pair_39a9 {
    __try_key_extraction_impl_usize_d27c(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_8c02(
    __with_key: __tree_cd45___emplace_unique_09e0_Lambda_1078,
    __without_key: __tree_cd45___emplace_unique_09e0_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_usize_ref_70780,
    __args_5: *mut tuple,
) -> pair_39a9 {
    __try_key_extraction_impl_usize_bd2f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_76ef(
    __with_key: __tree_36c3___emplace_unique_e714_Lambda_1078,
    __without_key: __tree_36c3___emplace_unique_e714_Lambda_1090,
    __args: *mut pair_const_usize_MoveOnlyType_usize,
) -> pair_7709 {
    __try_key_extraction_impl_usize_d464(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_7bb9(
    __with_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    __without_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __args: *mut usize,
    __args_4: *mut MoveOnlyType_usize,
) -> pair_7709 {
    __try_key_extraction_impl_usize_8aa9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528(
    __with_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    __without_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __args: *mut usize,
) -> pair_9877 {
    __try_key_extraction_impl_usize_34d0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab(
    __with_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    __without_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090,
    __args: *mut usize,
) -> pair_9877 {
    __try_key_extraction_impl_usize_57cb(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_Lambda_usize_ref(
    __with_key: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186,
    __without_key: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202,
    __args: *const usize,
) {
    __try_key_extraction_impl_usize_void_93d6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_u16_Lambda_Lambda_u16_ref(
    __with_key: __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078,
    __without_key: __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090,
    __args: *const u16,
) -> pair_64f5 {
    __try_key_extraction_impl_u16_a5ba(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_311d(
    __with_key: __tree_461a___emplace_unique_49ca_Lambda_1078,
    __without_key: __tree_461a___emplace_unique_49ca_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_UseCounterFeature_ref,
    __args_5: *mut tuple,
) -> pair_d47a {
    __try_key_extraction_impl_ded9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_AddressRegion_7330(
    __with_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    __without_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __args: *const AddressRegion,
) {
    __try_key_extraction_impl_AddressRegion_026a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_InlineCacheState_edfb(
    __with_key: __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_792,
    __without_key: __hash_table_InlineCacheState_18e2___emplace_unique_InlineCacheState_ref_Lambda_841,
    __args: *const InlineCacheState,
) -> pair_56a3 {
    __try_key_extraction_impl_InlineCacheState_ec53(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_523d(
    __with_key: __tree_c869___emplace_unique_c107_Lambda_1078,
    __without_key: __tree_c869___emplace_unique_c107_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_MachineRepresentation_ref,
    __args_5: *mut tuple,
) -> pair_d25f {
    __try_key_extraction_impl_e013(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_bb3d(
    __with_key: __tree_8ae9___emplace_unique_e76a_Lambda_1078,
    __without_key: __tree_8ae9___emplace_unique_e76a_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_MachineRepresentation_ref,
    __args_5: *mut tuple,
) -> pair_9a0b {
    __try_key_extraction_impl_1f2e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_9780(
    __with_key: __tree_c869___emplace_unique_4cf5_Lambda_1078,
    __without_key: __tree_c869___emplace_unique_4cf5_Lambda_1090,
    __args: *mut MachineRepresentation,
    __args_4: *mut vector_AllocatedOperand,
) -> pair_d25f {
    __try_key_extraction_impl_a5e8(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_a9a6(
    __with_key: __tree_8ae9___emplace_unique_61b6_Lambda_1078,
    __without_key: __tree_8ae9___emplace_unique_61b6_Lambda_1090,
    __args: *mut MachineRepresentation,
    __args_4: *mut vector_ConstantOperand,
) -> pair_9a0b {
    __try_key_extraction_impl_ad43(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_abd0(
    __with_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    __without_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __args: *mut MachineRepresentation,
    __args_4: *const i32,
) -> pair_8b38 {
    __try_key_extraction_impl_8f35(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_069b(
    __with_key: __tree_5dee___insert_range_unique_3453_Lambda_1186,
    __without_key: __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __args: *const pair_const_MachineRepresentation_i32,
) {
    __try_key_extraction_impl_dfdc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_NormalPage_ptr_fa6c(
    __with_key: __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078,
    __without_key: __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1090,
    __args: *mut *mut NormalPage,
) -> pair_1af8 {
    __try_key_extraction_impl_NormalPage_ptr_36bd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_a97a(
    __with_key: __tree_3934___insert_range_unique_04d2_Lambda_1186,
    __without_key: __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __args: *const PositionTableEntry,
) {
    __try_key_extraction_impl_e385(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_Type_Lambda_7fe7(
    __with_key: __hash_table_02c7___emplace_unique_1f7a_Lambda_792,
    __without_key: __hash_table_02c7___emplace_unique_1f7a_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_Type_ref,
    __args_5: *mut tuple,
) -> pair_7ff3 {
    __try_key_extraction_impl_Type_1a92(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_Tagged_Smi_afeb(
    __with_key: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    __without_key: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090,
    __args: *mut Tagged_Smi,
) -> pair_120e {
    __try_key_extraction_impl_Tagged_Smi_6d67(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_2978(
    __with_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __without_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __args: *const InstructionOperand,
) -> pair_5285 {
    __try_key_extraction_impl_4946(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_6f8d(
    __with_key: __tree_eda1___emplace_unique_963e_Lambda_1078,
    __without_key: __tree_eda1___emplace_unique_963e_Lambda_1090,
    __args: *mut pair_998d,
) -> pair_91cd {
    __try_key_extraction_impl_592d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Key_Lambda_83ab(
    __with_key: __tree_2a69___emplace_unique_a716_Lambda_1078,
    __without_key: __tree_2a69___emplace_unique_a716_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_Key_ref,
    __args_5: *mut tuple,
) -> pair_1d2b {
    __try_key_extraction_impl_Key_cccf(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_OpIndex_Lambda_ce29(
    __with_key: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    __without_key: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841,
    __args: *const OpIndex,
) -> pair_e0b7 {
    __try_key_extraction_impl_OpIndex_7360(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_OpIndex_Lambda_d9f6(
    __with_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    __without_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __args: *const OpIndex,
) -> pair_3a48 {
    __try_key_extraction_impl_OpIndex_08ec(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_OpIndex_Lambda_dd39(
    __with_key: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    __without_key: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202,
    __args: *const OpIndex,
) {
    __try_key_extraction_impl_OpIndex_void_0afe(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_NodeType_Lambda_4825(
    __with_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __without_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __args: *const NodeType,
) -> pair_6492 {
    __try_key_extraction_impl_NodeType_df3b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Node_ptr_Lambda_a1c0(
    __with_key: __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078,
    __without_key: __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1090,
    __args: *const *mut Node,
) -> pair_eff8 {
    __try_key_extraction_impl_Node_ptr_c98c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_6785(
    __with_key: __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_792,
    __without_key: __hash_table_1a75___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __args: *mut *mut MockPlatform_MockJobHandle,
) -> pair_6851 {
    __try_key_extraction_impl_7052(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_0882(
    __with_key: __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_792,
    __without_key: __hash_table_ccf1___emplace_unique_MockJobHandle_ptr_Lambda_841,
    __args: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> pair_dbf7 {
    __try_key_extraction_impl_a0b9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_4889(
    __with_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    __without_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __args: *const CanonicalTypeIndex,
) -> pair_88e2 {
    __try_key_extraction_impl_03e6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_ShuffleKey_4a5a(
    __with_key: __tree_b22f___emplace_unique_3ea4_Lambda_1078,
    __without_key: __tree_b22f___emplace_unique_3ea4_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_ShuffleKey_ref,
    __args_5: *mut tuple,
) -> pair_adc8 {
    __try_key_extraction_impl_ShuffleKey_cbea(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_ShuffleKey_b242(
    __with_key: __tree_b22f___insert_range_unique_8460_Lambda_1186,
    __without_key: __tree_b22f___insert_range_unique_8460_Lambda_1202,
    __args: *const pair_const_ShuffleKey_6bb4,
) {
    __try_key_extraction_impl_ShuffleKey_void_f6b1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_void_ptr_Lambda_Lambda_void_ptr(
    __with_key: __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078,
    __without_key: __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1090,
    __args: *mut *mut rt::c_void,
) -> pair_c44d {
    __try_key_extraction_impl_void_ptr_e9dc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_void_ptr_Lambda_f8e2(
    __with_key: __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186,
    __without_key: __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1202,
    __args: *const *mut rt::c_void,
) {
    __try_key_extraction_impl_void_ptr_void_8f19(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}
