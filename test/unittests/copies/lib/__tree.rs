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

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_internal::StrongRootAllocator___tree_node_usize_void_ptr;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::{__Cr_less_755af, __Cr_less_8c751};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_ddf07;
use crate::lib::__iterator::next::__Cr_next_T_isize_28_3408b;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::{
    allocator, allocator_176d, allocator_3e41, allocator_4e6e, allocator_5891, allocator_856a, allocator_94d0,
    allocator_c820, allocator_d23a, allocator_e7c9, allocator_ef50, allocator_f882,
};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_b004};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_T_43_01679, __Cr___construct_at_T_T_T_43_71945, __construct_at_T_T_i32_ref_T_43,
    __construct_at___tree_node___value_type_i32_i32_void_ptr_ptr,
};
use crate::lib::__memory::pointer_traits::{
    __Cr___static_fancy_pointer_cast_T_245_164bf, __Cr___static_fancy_pointer_cast_T_245_ec713, pointer_traits,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6153_26153, __Cr_unique_ptr_b539b, __Cr_unique_ptr_cc60_ccc60, __Cr_unique_ptr_cd7f_7cd7f,
    __Cr_unique_ptr_db01_cdb01, unique_ptr_01a6, unique_ptr_0361, unique_ptr_039c, unique_ptr_0702, unique_ptr_16b0,
    unique_ptr_23fa, unique_ptr_242f, unique_ptr_34e0, unique_ptr_3676, unique_ptr_3ef1, unique_ptr_3fa0,
    unique_ptr_42a6, unique_ptr_5aa9, unique_ptr_7285, unique_ptr_7f6c, unique_ptr_8cd4, unique_ptr_983b,
    unique_ptr_9a34, unique_ptr_a692, unique_ptr_a777, unique_ptr_bdbe, unique_ptr_cba8, unique_ptr_cbb3,
    unique_ptr_cbc0, unique_ptr_cde2, unique_ptr_d00f, unique_ptr_d316, unique_ptr_d67b, unique_ptr_da7d,
    unique_ptr_dc55, unique_ptr_ec4c, unique_ptr_f048, unique_ptr_f2a4, unique_ptr_f80f, unique_ptr_f89a,
};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed,
    __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45,
    __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090_396be, __Cr_op_eq_T_T_750d1,
    __Cr_op_eq_T_T_e4bd9, __Cr_op_ne_T_T_76893, __tree_0a7e, __tree_0a7e___emplace_unique_a656_Lambda_1078,
    __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090, __tree_0e98,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090, __tree_0e98___tree_deleter, __tree_2a69,
    __tree_2a69___copy_construct_tree_Lambda, __tree_2a69___emplace_unique_a716_Lambda_1078,
    __tree_2a69___emplace_unique_a716_Lambda_1090, __tree_2a69___tree_deleter, __tree_36c3,
    __tree_36c3___emplace_unique_e714_Lambda_1078, __tree_36c3___emplace_unique_e714_Lambda_1090,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090, __tree_3934,
    __tree_3934___insert_range_unique_04d2_Lambda_1186, __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __tree_461a___emplace_unique_49ca_Lambda_1078, __tree_461a___emplace_unique_49ca_Lambda_1090, __tree_5310,
    __tree_5310___emplace_unique_e345_Lambda_1078, __tree_5310___emplace_unique_e345_Lambda_1090, __tree_5dee,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __tree_5dee___insert_range_unique_3453_Lambda_1186, __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __tree_6a1b, __tree_8dbe, __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090, __tree_AddressRegion_e6d1,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202, __tree_Node_ptr_7bf9, __tree_OpIndex_6ba4,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202, __tree_RuneRange_8d85,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090, __tree_Tagged_Smi_480b,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090, __tree_a712, __tree_a712___tree_deleter,
    __tree_adff, __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1090, __tree_adff___tree_deleter, __tree_b22f,
    __tree_b22f___emplace_unique_3ea4_Lambda_1078, __tree_b22f___emplace_unique_3ea4_Lambda_1090,
    __tree_b22f___insert_range_unique_8460_Lambda_1186, __tree_b22f___insert_range_unique_8460_Lambda_1202,
    __tree_b4ae, __tree_b4ae___emplace_unique_1a62_Lambda_1078, __tree_b4ae___emplace_unique_1a62_Lambda_1090,
    __tree_b4ae___emplace_unique_1cb6_Lambda_1078, __tree_b4ae___emplace_unique_1cb6_Lambda_1090,
    __tree_b4ae___emplace_unique_8a04_Lambda_1078, __tree_b4ae___emplace_unique_8a04_Lambda_1090,
    __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078, __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090,
    __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078, __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090, __tree_b4ae___insert_range_unique_fe8b_Lambda_1186,
    __tree_b4ae___insert_range_unique_fe8b_Lambda_1202, __tree_b5e7, __tree_b927,
    __tree_b927___emplace_unique_0cba_Lambda_1078, __tree_b927___emplace_unique_0cba_Lambda_1090,
    __tree_b927___emplace_unique_d65e_Lambda_1078, __tree_b927___emplace_unique_d65e_Lambda_1090, __tree_cd45,
    __tree_cd45___emplace_unique_09e0_Lambda_1078, __tree_cd45___emplace_unique_09e0_Lambda_1090,
    __tree_cd45___emplace_unique_7b15_Lambda_1078, __tree_cd45___emplace_unique_7b15_Lambda_1090,
    __tree_const_iterator_17de, __tree_const_iterator_5da7, __tree_const_iterator_6732, __tree_const_iterator_8b6e,
    __tree_const_iterator_Node_ptr_cf3d, __tree_const_iterator_OpIndex_202a, __tree_const_iterator_RuneRange_47c9,
    __tree_const_iterator_ff28, __tree_const_iterator_i32_50d3, __tree_const_iterator_string_3d7e,
    __tree_const_iterator_usize_1501, __tree_dc5d, __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    __tree_dc5d___emplace_unique_fca6_Lambda_1090, __tree_dd3b, __tree_dd3b___emplace_unique_2381_Lambda_1078,
    __tree_dd3b___emplace_unique_2381_Lambda_1090, __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090, __tree_e42e,
    __tree_e42e___emplace_unique_7945_Lambda_1078, __tree_e42e___emplace_unique_7945_Lambda_1090,
    __tree_e42e___emplace_unique_b86e_Lambda_1078, __tree_e42e___emplace_unique_b86e_Lambda_1090,
    __tree_e42e___tree_deleter, __tree_ec7b, __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090, __tree_eda1,
    __tree_eda1___emplace_unique_963e_Lambda_1078, __tree_eda1___emplace_unique_963e_Lambda_1090,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_f32_less_f32_allocator_f32,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090, __tree_f332, __tree_f332___tree_deleter,
    __tree_f4a3, __tree_f64_less_f64_allocator_f64,
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090, __tree_f6fe,
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078,
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090, __tree_i16_less_i16_allocator_i16,
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090, __tree_i32_less_i32_ZoneIntAllocator,
    __tree_i32_less_i32_allocator_i32, __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186,
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202,
    __tree_i32_less_i32_b11c, __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090, __tree_i32_less_i32_b11c___tree_deleter,
    __tree_i64_less_i64_allocator_i64, __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090, __tree_i8_less_i8_allocator_i8,
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090, __tree_isize_less_isize_allocator_isize,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090, __tree_iterator_03f3,
    __tree_iterator_0c80, __tree_iterator_1821, __tree_iterator_33c5, __tree_iterator_42c5, __tree_iterator_5292,
    __tree_iterator_5447, __tree_iterator_5d76, __tree_iterator_730f, __tree_iterator_7924, __tree_iterator_8062,
    __tree_iterator_9011, __tree_iterator_988f, __tree_iterator_9bf2, __tree_iterator_OpIndex_7dd7,
    __tree_iterator_RuneRange_33a8, __tree_iterator_Tagged_Smi_4960, __tree_iterator_a877, __tree_iterator_ae44,
    __tree_iterator_b2cb, __tree_iterator_e4d2, __tree_iterator_e863, __tree_iterator_f32_0d29, __tree_iterator_f4c3,
    __tree_iterator_f64_cf1f, __tree_iterator_i16_fd76, __tree_iterator_i32_4dcd, __tree_iterator_i64_2685,
    __tree_iterator_i8_f7c6, __tree_iterator_isize_eb40, __tree_iterator_string_d3f1, __tree_iterator_u16_be7a,
    __tree_iterator_u32_7c70, __tree_iterator_u64_778a, __tree_iterator_u8_07f8, __tree_iterator_usize_c8e3,
    __tree_max, __tree_min, __tree_node_1bd3, __tree_node_4573, __tree_node___value_type_Key_Key_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_u32_i32_void_ptr,
    __tree_node___value_type_usize_bool_void_ptr, __tree_node_a337, __tree_node_base_void_ptr, __tree_node_caf4,
    __tree_node_destructor, __tree_node_destructor_67a6, __tree_node_fa79, __tree_node_string_void_ptr,
    __tree_string_0721, __tree_string_0721___emplace_unique_string_Lambda_1078,
    __tree_string_0721___emplace_unique_string_Lambda_1090, __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    __tree_string_0721___insert_range_unique_402a_Lambda_1202, __tree_string_f36e,
    __tree_string_f36e___copy_assign_tree_Lambda_1656, __tree_string_f36e___copy_assign_tree_Lambda_1657,
    __tree_string_f36e___copy_construct_tree_Lambda, __tree_string_f36e___tree_deleter,
    __tree_u16_less_u16_allocator_u16, __tree_u32_less_u32_allocator_u32,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078,
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090, __tree_u64_less_u64_allocator_u64,
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090, __tree_u8_less_u8_allocator_u8,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090, __tree_usize_less_usize_allocator_usize,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186,
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202,
    __tree_usize_less_usize_b382, __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090, __tree_usize_less_usize_b382___tree_deleter,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::make_transparent::{__Cr___as_transparent_T_47_66c33, __Cr___as_transparent_T_47_711c7};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47, __Cr___lazy_synth_three_way_comparator_e8545,
    __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d, __lazy_compare_result,
    __lazy_compare_result_LengthThenLex_string_string, __lazy_synth_three_way_comparator_LengthThenLex_string_string,
    __lazy_synth_three_way_comparator_less_f32_f32, __lazy_synth_three_way_comparator_less_f64_f64,
    __lazy_synth_three_way_comparator_less_i16_i16, __lazy_synth_three_way_comparator_less_i32_i32_i32,
    __lazy_synth_three_way_comparator_less_i64_i64, __lazy_synth_three_way_comparator_less_i8_i8,
    __lazy_synth_three_way_comparator_less_isize_isize, __lazy_synth_three_way_comparator_less_u64_u64,
    __lazy_synth_three_way_comparator_less_u8_u8,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_8d36b, __Cr_get_T_610_df36d, pair, pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32,
    pair_const_i32_string, pair_const_string_5cdf, pair_const_string_9b1d, pair_const_string_CapturedOperation,
    pair_const_string_ExportSnapshot, pair_const_string_Global_Module, pair_const_string_JsonValue,
    pair_const_string_Value, pair_const_string_i32, pair_const_usize_MoveOnlyType_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{
    __lazy_synth_three_way_comparator_5a9e, __lazy_synth_three_way_comparator_6095,
    __lazy_synth_three_way_comparator_79e4, __lazy_synth_three_way_comparator_8186,
    __lazy_synth_three_way_comparator_9876, __lazy_synth_three_way_comparator_b5b6,
    __lazy_synth_three_way_comparator_dc40, __map_value_compare_c6e9, __map_value_compare_string_f113,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{
    __value_type, __value_type_ShuffleKey_const_array_i8_16, __value_type_i32_MoveOnlyType_i32,
    __value_type_i32_string, __value_type_string_CapturedOperation, __value_type_string_ExportSnapshot,
    __value_type_string_Global_Module, __value_type_string_JsonValue, __value_type_string_Value,
    __value_type_string_i32, __value_type_string_unique_ptr_GcHistogram, __value_type_string_unique_ptr_vector_i32,
    __value_type_usize_MoveOnlyType_usize,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
use crate::src::base::address_region::AddressRegion;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, InstructionOperand};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_060e, __construct_at_08b4, __construct_at_0a61, __construct_at_0ede, __construct_at_1312,
    __construct_at_138e, __construct_at_2307, __construct_at_2a0a, __construct_at_38f5, __construct_at_465f,
    __construct_at_6832, __construct_at_6e01, __construct_at_8116, __construct_at_8727, __construct_at_aa4f,
    __construct_at_bb88, __construct_at_e6b8,
};
use crate::test_::unittests::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_72756,
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528,
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab, __try_key_extraction_069b,
    __try_key_extraction_2978, __try_key_extraction_311d, __try_key_extraction_6f8d,
    __try_key_extraction_AddressRegion_7330, __try_key_extraction_Key_Lambda_83ab,
    __try_key_extraction_OpIndex_Lambda_d9f6, __try_key_extraction_OpIndex_Lambda_dd39,
    __try_key_extraction_RuneRange_Lambda_2355, __try_key_extraction_RuneRange_Lambda_af6b,
    __try_key_extraction_ShuffleKey_4a5a, __try_key_extraction_ShuffleKey_b242, __try_key_extraction_Tagged_Smi_afeb,
    __try_key_extraction_a97a, __try_key_extraction_abd0, __try_key_extraction_f32_Lambda_Lambda_f32_ref,
    __try_key_extraction_f64_Lambda_Lambda_f64_ref, __try_key_extraction_i16_Lambda_Lambda_i16_ref,
    __try_key_extraction_i32_Lambda_0905, __try_key_extraction_i32_Lambda_1467, __try_key_extraction_i32_Lambda_1767,
    __try_key_extraction_i32_Lambda_2e2f, __try_key_extraction_i32_Lambda_331e, __try_key_extraction_i32_Lambda_3a27,
    __try_key_extraction_i32_Lambda_52fc, __try_key_extraction_i32_Lambda_817a, __try_key_extraction_i32_Lambda_8e8d,
    __try_key_extraction_i32_Lambda_99a6, __try_key_extraction_i32_Lambda_Lambda_i32_ref_i32,
    __try_key_extraction_i32_Lambda_eb12, __try_key_extraction_i64_Lambda_Lambda_i64_ref,
    __try_key_extraction_i8_Lambda_Lambda_i8_ref, __try_key_extraction_isize_Lambda_Lambda_isize,
    __try_key_extraction_isize_Lambda_Lambda_isize_ref, __try_key_extraction_string_Lambda_1745,
    __try_key_extraction_string_Lambda_2160, __try_key_extraction_string_Lambda_4423,
    __try_key_extraction_string_Lambda_697c, __try_key_extraction_string_Lambda_8728,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_string_Lambda_Lambda_string_ref,
    __try_key_extraction_string_Lambda_c857, __try_key_extraction_string_Lambda_d307,
    __try_key_extraction_string_Lambda_e0cd, __try_key_extraction_string_Lambda_ecb6,
    __try_key_extraction_u16_Lambda_Lambda_u16_ref, __try_key_extraction_u32_Lambda_Lambda_u32,
    __try_key_extraction_u32_Lambda_e30d, __try_key_extraction_u64_Lambda_Lambda_u64_ref,
    __try_key_extraction_u8_Lambda_Lambda_u8_ref, __try_key_extraction_usize_Lambda_76ef,
    __try_key_extraction_usize_Lambda_7bb9, __try_key_extraction_usize_Lambda_8056,
    __try_key_extraction_usize_Lambda_8c02, __try_key_extraction_usize_Lambda_Lambda_usize_ref,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

impl __tree_node___value_type_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_f4c9(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_39ed7<*const i32>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::construct_7005(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string> {
    #[inline]
    pub unsafe fn ctor_6fbc(
        this: *mut Self,
        __na: allocator_d23a,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_d23a>::construct_22b8(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_60db(this: *mut Self, __na: allocator_d23a, __args: *mut pair_const_i32_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_d23a>::__Cr_construct_T_T_T_361_7f4f5::<CrashKeyId>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32> {
    #[inline]
    pub unsafe fn ctor_1c6c(
        this: *mut Self,
        __na: allocator_e7c9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const i32>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e7c9>::construct_f4c8(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_5a41(this: *mut Self, __na: allocator_e7c9, __args: *mut pair_const_i32_MoveOnlyType_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_e7c9>::construct_b507(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value> {
    #[inline]
    pub unsafe fn ctor_1372(this: *mut Self, __na: allocator_856a, __args: *mut pair_const_string_Value) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_856a>::construct_d319(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    #[inline]
    pub unsafe fn ctor_066d(
        this: *mut Self,
        __na: allocator_ef50,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ef50>::construct_pair_const_string_i32_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn ctor_ac4a(this: *mut Self, __na: allocator_ef50, __args: *mut pair_const_string_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_ef50>::__Cr_construct_T_T_T_361_bc783::<i32>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot> {
    #[inline]
    pub unsafe fn ctor_e61b(
        this: *mut Self,
        __na: allocator_3e41,
        __args: *const basic_string<i8>,
        __args_3: *mut ModuleGraphTest_ExportSnapshot,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_3e41>::__Cr_construct_T_T_string_ref_T_361_fb2d9::<ModuleGraphTest_ExportSnapshot>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module> {
    #[inline]
    pub unsafe fn ctor_e63b(
        this: *mut Self,
        __na: allocator_5891,
        __args: *mut basic_string<i8>,
        __args_3: *mut Global<Module>,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_5891>::construct_f66b(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation> {
    #[inline]
    pub unsafe fn ctor_32b7(
        this: *mut Self,
        __na: allocator_f882,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f882>::construct_c1ab(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_5f24(this: *mut Self, __na: allocator_f882, __args: *mut pair_const_string_CapturedOperation) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_f882>::construct_990d(__na, Self::__get_value(this), __args);
    }
}

impl __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    #[inline]
    pub unsafe fn ctor_720f(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_4e6e>::construct_5bc3(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_usize_bool_void_ptr {
    #[inline]
    pub unsafe fn ctor_873d(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const usize>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_c91b3::<
            allocator<Self>,
            usize,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_89ce(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*mut usize>,
        __args_4: __Cr_tuple_ae173,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_361_e6b3b::<
            allocator<Self>,
            usize,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize> {
    #[inline]
    pub unsafe fn ctor_d9e5(this: *mut Self, __na: allocator_94d0, __args: *mut pair_const_usize_MoveOnlyType_usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_94d0>::construct_81c8(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_6dc5(this: *mut Self, __na: allocator_94d0, __args: usize, __args_3: *mut MoveOnlyType<usize>) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::new();
        allocator_traits::<allocator_94d0>::construct_3ebf(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_destructor<allocator_856a> {
    #[inline]
    pub unsafe fn call___tree_node_40e4_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_856a>::__Cr_destroy_T_T_372_fb3e1(
                *(*this).__na_,
                __Cr___tree_node_c55ed::<__value_type_string_Value, pair_const_string_Value>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_856a>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_c820> {
    #[inline]
    pub unsafe fn call___tree_node_f348_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_c820>::destroy_3372(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_c820>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_176d> {
    #[inline]
    pub unsafe fn call___tree_node_e372_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_176d>::destroy_f2ab(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_176d>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_5891> {
    #[inline]
    pub unsafe fn call___tree_node_8d84_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_5891>::destroy_c37b(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_Global_Module, pair_const_string_Global_Module>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_5891>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator_f882> {
    #[inline]
    pub unsafe fn call___tree_node_977d_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_f882>::destroy_e879(*(*this).__na_, __Cr___tree_node_c55ed::<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator_f882>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_67a6 {
    #[inline]
    pub unsafe fn call___tree_node_i32_void_ptr_ptr(this: *mut Self, __p: *mut __Cr___tree_node_51565<i32>) {
        if !__p.is_null() {
            allocator_traits_b004::__Cr_deallocate_T_T_usize_8f731((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor<StrongRootAllocator___tree_node_usize_void_ptr> {
    #[inline]
    pub unsafe fn call___tree_node_usize_void_ptr_ptr(this: *mut Self, __p: *mut __Cr___tree_node_c55ed<usize, usize>) {
        if !__p.is_null() {
            allocator_traits::<StrongRootAllocator___tree_node_usize_void_ptr>::__Cr_deallocate_T_T_usize_64ce3(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_c1c25(this: *const Self) -> *const RuneRange {
        pointer_traits::<*const RuneRange>::pointer_to(<__Cr___tree_node_51565<RuneRange>>::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(this: *mut Self, __a: RecyclingZoneAllocator<i32>) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        (*this).__node_alloc_ = RecyclingZoneAllocator::<__Cr___tree_node_51565<i32>>::new_T::<i32>(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0eb23(this: *mut Self) {
        Self::destroy___tree_node_i32_void_ptr_ptr(this, Self::__root::<__Cr___tree_node_51565<i32>>(this));
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_i32_ref_i32_ref_1076_bf55d(
        this: *mut Self,
        __args: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587(
            __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_i32_void_ptr_ptr(this: *mut Self, __nd: *mut __Cr___tree_node_51565<i32>) {
        __tree_i32_less_i32_b11c___tree_deleter::call___tree_node_i32_void_ptr_ptr(
            &mut __tree_i32_less_i32_b11c___tree_deleter::new(&raw mut (*this).__node_alloc_),
            __nd,
        );
    }

    pub unsafe fn __construct_node_i32_ref_i32_ref_2042(this: *mut Self, __args: *const i32) -> unique_ptr_5aa9 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5aa9::new_T_T_176(
            allocator_traits_b004::__Cr_allocate_T_usize_5cf85(na, 1),
            __tree_node_destructor_67a6::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_43_71945::<
            i32,
            i32,
            *mut RecyclingZoneAllocator<__Cr___tree_node_51565<i32>>,
            RecyclingZoneAllocator<__Cr___tree_node_51565<i32>>,
        >(unique_ptr_5aa9::op_deref(&raw const h), na, *__args);
        (*unique_ptr_5aa9::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor_ZoneIntAllocator_ref(this: *mut Self, __a: ZoneAllocator<i32>) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        (*this).__node_alloc_ = ZoneAllocator::<__Cr___tree_node_51565<i32>>::new_T::<i32>(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn ctor_StrongRootAllocator_usize_ref(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = StrongRootAllocator___tree_node_usize_void_ptr::new_StrongRootAllocator_usize_ref(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7fe07(this: *mut Self) {
        Self::destroy___tree_node_usize_void_ptr_ptr(this, Self::__root::<__Cr___tree_node_c55ed<usize, usize>>(this));
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_usize_usize_ref_1076_104fe(
        this: *mut Self,
        __args: *mut usize,
    ) -> pair<__tree_iterator_usize_c8e3, bool> {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab(
            __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_usize_void_ptr_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<usize, usize>,
    ) {
        __tree_usize_less_usize_b382___tree_deleter::call___tree_node_usize_void_ptr_ptr(
            &mut __tree_usize_less_usize_b382___tree_deleter::new(
                this as *mut StrongRootAllocator___tree_node_usize_void_ptr,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_usize(this: *mut Self, __args: usize) -> unique_ptr_f048 {
        let na = Self::__node_alloc::<StrongRootAllocator___tree_node_usize_void_ptr>(this);
        let mut h = unique_ptr_f048::new_T_T_176(
            allocator_traits::<StrongRootAllocator___tree_node_usize_void_ptr>::__Cr_allocate_T_usize_b01f5(na, 1),
            __tree_node_destructor::<StrongRootAllocator___tree_node_usize_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __Cr___construct_at_T_T_T_43_01679::<
            usize,
            usize,
            StrongRootAllocator___tree_node_usize_void_ptr,
            StrongRootAllocator___tree_node_usize_void_ptr,
        >(unique_ptr_f048::op_deref(&raw const h), *na, __args);
        (*unique_ptr_f048::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn op_assign___tree_OpIndex_6ba4_ref(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign___tree_OpIndex_6ba4_ref(this, __t, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __emplace_unique_OpIndex_ref(
        this: *mut Self,
        __args: *const OpIndex,
    ) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
        __try_key_extraction_OpIndex_Lambda_d9f6(
            __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_070b(this: *mut Self, mut __first: *const OpIndex, __last: *const OpIndex) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<OpIndex>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<OpIndex>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f80f::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_24ff5(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<OpIndex>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<OpIndex>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_51565<OpIndex>>(this))));
        while __first != __last {
            __try_key_extraction_OpIndex_Lambda_dd39(
                __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202 {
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
    pub unsafe fn find_OpIndex_const(this: *const Self, __key: *const OpIndex) -> __tree_const_iterator_OpIndex_202a {
        let mut parts = Self::__find_equal_OpIndex_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_51565<OpIndex>>(this);
        }
        __tree_const_iterator_OpIndex_202a::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<OpIndex>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_OpIndex_const(
        this: *const Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_OpIndex_OpIndex_ref_1944_e6cac(this as *mut Self, __v)
    }

    pub unsafe fn __move_assign___tree_OpIndex_6ba4_ref(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr_destroy_T_057d3(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<OpIndex>>(
                (*Self::__end_node(this)).__left_,
            ),
        );
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __Cr_less_755af::<OpIndex>::__Cr_op_assign_T_73195(
            this as *mut __Cr_less_755af<OpIndex>,
            *(__t as *mut __Cr_less_755af<OpIndex>),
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

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __Cr___find_equal_OpIndex_OpIndex_ref_1944_e6cac(
        this: *mut Self,
        __v: *const OpIndex,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<OpIndex>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<OpIndex>(*Self::__Cr_value_comp_675a7(this));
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
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __Cr_dtor_03bb6(this: *mut Self) {
        Self::destroy___tree_node_40e4_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_string_Value(
        this: *mut Self,
        __args: *mut pair_const_string_Value,
    ) -> pair<__tree_iterator_5292, bool> {
        __try_key_extraction_string_Lambda_1745(
            __tree_adff___emplace_unique_pair_string_Value_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_adff___emplace_unique_pair_string_Value_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_pair_string_Value(
        this: *mut Self,
        __p: __tree_const_iterator_6732,
        __args: *mut pair_const_string_Value,
    ) -> pair<__tree_iterator_5292, bool> {
        __try_key_extraction_string_Lambda_2160(
            __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_40e4_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    ) {
        __tree_adff___tree_deleter::call___tree_node_40e4_ptr(
            &mut __tree_adff___tree_deleter::new(this as *mut allocator_856a),
            __nd,
        );
    }

    pub unsafe fn __find_equal_string___tree_const_iterator_6732(
        this: *mut Self,
        __hint: __tree_const_iterator_6732,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<
            __value_type_string_Value,
            __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
        >(
            __hint,
            __tree_const_iterator_6732::__Cr_new_T_f762f(Self::end::<
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >(this)),
        ) || (*Self::__Cr_value_comp_675a7(this))
            .call_string_ref(__v, __tree_const_iterator_6732::__Cr_op_deref_const_5e1ef(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<
                __value_type_string_Value,
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >(
                prior,
                __tree_const_iterator_6732::__Cr_new_T_f762f(Self::begin::<
                    __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
                >(this)),
            ) || {
                let this_1 = Self::__Cr_value_comp_675a7(this) as *const __map_value_compare_string_f113;
                let a_2 = __tree_const_iterator_6732::__Cr_op_deref_const_5e1ef(__tree_const_iterator_6732::op_dec(
                    &raw mut prior,
                ));
                (*this_1).call_pair_const_string_Value_ref(a_2, __v)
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
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>>(prior.__ptr_)).base.__right_);
            }
            // __v <= *prev(__hint)
            return Self::__Cr___find_equal_string_ref_1944_0ce85(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this)).call_pair_const_string_Value_ref(
            __tree_const_iterator_6732::__Cr_op_deref_const_5e1ef(&raw const __hint),
            __v,
        ) {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<
                __value_type_string_Value,
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >(__hint, 1);
            if __Cr_op_eq_T_T_750d1::<
                __value_type_string_Value,
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >(
                next,
                __tree_const_iterator_6732::__Cr_new_T_f762f(Self::end::<
                    __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
                >(this)),
            ) || (*Self::__Cr_value_comp_675a7(this))
                .call_string_ref(__v, __tree_const_iterator_6732::__Cr_op_deref_const_5e1ef(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_6732::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
                        >(__hint.__ptr_))
                        .base
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__Cr___find_equal_string_ref_1944_0ce85(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }

    pub unsafe fn __construct_node_pair_string_Value(
        this: *mut Self,
        __args: *mut pair_const_string_Value,
    ) -> unique_ptr_a692 {
        let na = Self::__node_alloc::<allocator_856a>(this);
        let mut h = unique_ptr_a692::new_T_T_176(
            allocator_traits::<allocator_856a>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_856a>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_138e(unique_ptr_a692::op_deref(&raw const h), *na, __args);
        (*unique_ptr_a692::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __Cr_dtor_2fe79(this: *mut Self) {
        Self::destroy___tree_node_f348_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy___tree_node_f348_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>,
    ) {
        __tree_a712___tree_deleter::call___tree_node_f348_ptr(
            &mut __tree_a712___tree_deleter::new(this as *mut allocator_c820),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_1e33f(this: *mut Self) {
        Self::destroy___tree_node_f348_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>>(
                this,
            ),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __Cr_dtor_8e035(this: *mut Self) {
        Self::destroy___tree_node_e372_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy___tree_node_e372_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>,
    ) {
        __tree_f332___tree_deleter::call___tree_node_e372_ptr(
            &mut __tree_f332___tree_deleter::new(this as *mut allocator_176d),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_062ba(this: *mut Self) {
        Self::destroy___tree_node_e372_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>>(
                this,
            ),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __Cr_dtor_cfbee(this: *mut Self) {
        Self::destroy___tree_node_8d84_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut Global<Module>,
    ) -> pair<__tree_iterator_9bf2, bool> {
        __try_key_extraction_string_Lambda_e0cd(
            __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_8d84_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
    ) {
        __tree_0e98___tree_deleter::call___tree_node_8d84_ptr(
            &mut __tree_0e98___tree_deleter::new(this as *mut allocator_5891),
            __nd,
        );
    }

    pub unsafe fn __Cr_clear_f30b1(this: *mut Self) {
        Self::destroy___tree_node_8d84_ptr(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>>(
                this,
            ),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    pub unsafe fn __construct_node_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut Global<Module>,
    ) -> unique_ptr_983b {
        let na = Self::__node_alloc::<allocator_5891>(this);
        let mut h = unique_ptr_983b::new_T_T_176(
            allocator_traits::<allocator_5891>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_5891>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_465f(unique_ptr_983b::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_983b::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __Cr_dtor_d55d4(this: *mut Self) {
        Self::destroy___tree_node_977d_ptr(
            this,
            Self::__root::<
                __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_7945(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_03f3, bool> {
        __try_key_extraction_string_Lambda_8728(
            __tree_e42e___emplace_unique_7945_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e42e___emplace_unique_7945_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_b86e(
        this: *mut Self,
        __args: *mut pair_const_string_CapturedOperation,
    ) -> pair<__tree_iterator_03f3, bool> {
        __try_key_extraction_string_Lambda_c857(
            __tree_e42e___emplace_unique_b86e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_e42e___emplace_unique_b86e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy___tree_node_977d_ptr(
        this: *mut Self,
        __nd: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    ) {
        __tree_e42e___tree_deleter::call___tree_node_977d_ptr(
            &mut __tree_e42e___tree_deleter::new(this as *mut allocator_f882),
            __nd,
        );
    }

    pub unsafe fn __construct_node_3cac(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_3fa0 {
        let na = Self::__node_alloc::<allocator_f882>(this);
        let mut h = unique_ptr_3fa0::new_T_T_176(
            allocator_traits::<allocator_f882>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_f882>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_bb88(unique_ptr_3fa0::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_3fa0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_6094(
        this: *mut Self,
        __args: *mut pair_const_string_CapturedOperation,
    ) -> unique_ptr_3fa0 {
        let na = Self::__node_alloc::<allocator_f882>(this);
        let mut h = unique_ptr_3fa0::new_T_T_176(
            allocator_traits::<allocator_f882>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_f882>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_38f5(unique_ptr_3fa0::op_deref(&raw const h), *na, __args);
        (*unique_ptr_3fa0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __emplace_unique_f64_ref(
        this: *mut Self,
        __args: *const f64,
    ) -> pair<__tree_iterator_f64_cf1f, bool> {
        __try_key_extraction_f64_Lambda_Lambda_f64_ref(
            __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_f64(
        this: *mut Self,
        __v: *const f64,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<f64, f64>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_f64_f64::call_f64_ref(
                *__v,
                *__Cr___tree_node_c55ed::<f64, f64>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<f64, f64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<f64, f64>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<f64, f64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<f64, f64>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<f64, f64>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __emplace_unique_f32_ref(
        this: *mut Self,
        __args: *const f32,
    ) -> pair<__tree_iterator_f32_0d29, bool> {
        __try_key_extraction_f32_Lambda_Lambda_f32_ref(
            __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_f32(
        this: *mut Self,
        __v: *const f32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<f32>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_f32_f32::call_f32_ref(
                *__v,
                *<__Cr___tree_node_51565<f32>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<f32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<f32>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<f32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<f32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<f32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __emplace_unique_i32(this: *mut Self, __args: *mut i32) -> pair<__tree_iterator_i32_4dcd, bool> {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915(
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_hint_unique_i32(
        this: *mut Self,
        __p: __tree_const_iterator_i32_50d3,
        __args: *mut i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29(
            __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122 {
                this_: this,
                __p,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_const_i32_ptr_const_i32_ptr(
        this: *mut Self,
        mut __first: *const i32,
        __last: *const i32,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<i32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_8cd4::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_24ff5(this, *__first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<i32>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_51565<i32>>(this))));
        while __first != __last {
            __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_72756(
                __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202 {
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
    pub unsafe fn __Cr_find_i32_i32_ref_const_1267_c1fcb(
        this: *const Self,
        __key: *const i32,
    ) -> __tree_const_iterator_i32_50d3 {
        let mut parts = Self::__Cr___find_equal_i32_i32_ref_const_1437_fbdd3(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__Cr___tree_node_51565<i32>>(this);
        }
        __tree_const_iterator_i32_50d3::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i32>,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i32_i32_ref_const_1437_fbdd3(
        this: *const Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_i32_i32_ref_1944_48fc2(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_i32___tree_const_iterator_i32_50d3(
        this: *mut Self,
        __hint: __tree_const_iterator_i32_50d3,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        if __Cr_op_eq_T_T_750d1::<i32, __Cr___tree_node_51565<i32>>(
            __hint,
            __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(Self::end::<__Cr___tree_node_51565<i32>>(this)),
        ) || (*Self::__Cr_value_comp_675a7(this)).__Cr_call_T_T_const_07e87(
            *__v,
            *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const __hint),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if __Cr_op_eq_T_T_750d1::<i32, __Cr___tree_node_51565<i32>>(
                prior,
                __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(Self::begin::<__Cr___tree_node_51565<i32>>(this)),
            ) || {
                let this_2 = Self::__Cr_value_comp_675a7(this) as *const __Cr_less_755af<i32>;
                let p_3 = __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(
                    __tree_const_iterator_i32_50d3::op_dec(&raw mut prior),
                );
                (*this_2).__Cr_call_T_T_const_07e87(*p_3, *__v)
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
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(prior.__ptr_, &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_end_node___tree_node_base_void_ptr_ptr, __Cr___tree_node_51565<i32>>(prior.__ptr_)).__right_);
            }
            // __v <= *prev(__hint)
            return Self::__Cr___find_equal_i32_i32_ref_1944_48fc2(this, __v);
        }
        if (*Self::__Cr_value_comp_675a7(this)).__Cr_call_T_T_const_07e87(
            *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const __hint),
            *__v,
        ) {
            // check after
            // *__hint < __v
            let next = __Cr_next_T_isize_28_3408b::<i32, __Cr___tree_node_51565<i32>>(__hint, 1);
            if __Cr_op_eq_T_T_750d1::<i32, __Cr___tree_node_51565<i32>>(
                next,
                __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(Self::end::<__Cr___tree_node_51565<i32>>(this)),
            ) || (*Self::__Cr_value_comp_675a7(this)).__Cr_call_T_T_const_07e87(
                *__v,
                *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const next),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_i32_50d3::__get_np(&raw const __hint)).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __hint.__ptr_,
                        &raw mut (*__Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                            __Cr___tree_node_51565<i32>,
                        >(__hint.__ptr_))
                        .__right_,
                    );
                }
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__Cr___find_equal_i32_i32_ref_1944_48fc2(this, __v);
        }
        // else __v == *__hint
        *__dummy = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            __tree_node_base_void_ptr,
        >(__hint.__ptr_);
        pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__hint.__ptr_, __dummy)
    }

    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_c8624(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<i32, __Cr___tree_node_51565<i32>>(i, Self::end::<__Cr___tree_node_51565<i32>>(this)) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__Cr___tree_node_51565<i32>>(
            this,
            __tree_const_iterator_i32_50d3::__Cr_new_T_f762f(i),
        );
        1
    }

    pub unsafe fn __Cr___count_unique_i32_i32_ref_const_2244_b0bba(this: *const Self, __k: *const i32) -> usize {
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

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __emplace_unique_i64_ref(
        this: *mut Self,
        __args: *const i64,
    ) -> pair<__tree_iterator_i64_2685, bool> {
        __try_key_extraction_i64_Lambda_Lambda_i64_ref(
            __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_i64(
        this: *mut Self,
        __v: *const i64,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<i64, i64>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_i64_i64::call_i64_ref(
                *__v,
                *__Cr___tree_node_c55ed::<i64, i64>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<i64, i64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<i64, i64>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<i64, i64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<i64, i64>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<i64, i64>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __emplace_unique_isize_ref(
        this: *mut Self,
        __args: *const isize,
    ) -> pair<__tree_iterator_isize_eb40, bool> {
        __try_key_extraction_isize_Lambda_Lambda_isize_ref(
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_isize(
        this: *mut Self,
        __args: *mut isize,
    ) -> pair<__tree_iterator_isize_eb40, bool> {
        __try_key_extraction_isize_Lambda_Lambda_isize(
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_isize_isize_ref_1259_20ee8(
        this: *mut Self,
        __key: *const isize,
    ) -> __tree_iterator_isize_eb40 {
        let mut parts = Self::__Cr___find_equal_isize_isize_ref_1944_eeebf(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<isize, isize>>(this);
        }
        __tree_iterator_isize_eb40::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<isize, isize>,
        >(*match_))
    }

    pub unsafe fn __Cr___find_equal_isize_isize_ref_1944_eeebf(
        this: *mut Self,
        __v: *const isize,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<isize, isize>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_isize_isize::call_isize_ref(
                *__v,
                *__Cr___tree_node_c55ed::<isize, isize>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<isize, isize>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<isize, isize>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<isize, isize>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<isize, isize>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<isize, isize>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __emplace_unique_RuneRange_ref(
        this: *mut Self,
        __args: *const RuneRange,
    ) -> pair<__tree_iterator_RuneRange_33a8, bool> {
        __try_key_extraction_RuneRange_Lambda_2355(
            __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_RuneRange(
        this: *mut Self,
        __args: *mut RuneRange,
    ) -> pair<__tree_iterator_RuneRange_33a8, bool> {
        __try_key_extraction_RuneRange_Lambda_af6b(
            __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_RuneRange(this: *mut Self, __key: *const RuneRange) -> __tree_iterator_RuneRange_33a8 {
        let mut parts = Self::__find_equal_RuneRange(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_51565<RuneRange>>(this);
        }
        __tree_iterator_RuneRange_33a8::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RuneRange>,
        >(*match_))
    }

    pub unsafe fn __find_equal_RuneRange(
        this: *mut Self,
        __v: *const RuneRange,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<RuneRange>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<RuneRangeLess, RuneRange>::new(transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<RuneRangeLess, RuneRange>::call(
                &raw const comp,
                __v,
                <__Cr___tree_node_51565<RuneRange>>::__get_value(nd),
            );
            if __lazy_compare_result::<RuneRangeLess, RuneRange>::__Cr___less_const_f2e3e(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RuneRange>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RuneRange>,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<RuneRangeLess, RuneRange>::__Cr___greater_const_56769(&raw const comp_res)
            {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<RuneRange>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<RuneRange>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<RuneRange>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __emplace_unique_i16_ref(
        this: *mut Self,
        __args: *const i16,
    ) -> pair<__tree_iterator_i16_fd76, bool> {
        __try_key_extraction_i16_Lambda_Lambda_i16_ref(
            __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_i16(
        this: *mut Self,
        __v: *const i16,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<i16>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_i16_i16::call_i16_ref(
                *__v,
                *<__Cr___tree_node_51565<i16>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i16>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i16>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i16>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i16>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i16>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ref(this: *mut Self, __args: *const i8) -> pair<__tree_iterator_i8_f7c6, bool> {
        __try_key_extraction_i8_Lambda_Lambda_i8_ref(
            __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_i8(
        this: *mut Self,
        __v: *const i8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<i8>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_i8_i8::call_i8_ref(
                *__v,
                *<__Cr___tree_node_51565<i8>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i8>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i8>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<i8>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<i8>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i8>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_i32_ref(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_0905(
            __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1a62(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_817a(
            __tree_b4ae___emplace_unique_1a62_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_1a62_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_8a04(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_39ed7<*mut i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_52fc(
            __tree_b4ae___emplace_unique_8a04_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_8a04_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1cb6(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_39ed7<*const i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_99a6(
            __tree_b4ae___emplace_unique_1cb6_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_1cb6_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_Lambda_i32_ref_i32(
            __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32(
        this: *mut Self,
        __args: *mut pair<i32, i32>,
    ) -> pair<__tree_iterator_730f, bool> {
        __try_key_extraction_i32_Lambda_eb12(
            __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_fe8b(
        this: *mut Self,
        mut __first: *const pair<i32, i32>,
        __last: *const pair<i32, i32>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cba8::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_24ff5(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __tree_node___value_type_i32_i32_void_ptr,
            >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node___value_type_i32_i32_void_ptr,
                __tree_node_base_void_ptr,
            >(Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this))));
        while __first != __last {
            __try_key_extraction_i32_Lambda_1467(
                __tree_b4ae___insert_range_unique_fe8b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_b4ae___insert_range_unique_fe8b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    pub unsafe fn __construct_node_i32_ref_i32_ref(this: *mut Self, __args: i32, __args_2: i32) -> unique_ptr_cba8 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_i32_i32_void_ptr>>(this);
        let mut h = unique_ptr_cba8::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_T_T_i32_ref_T_43::<
            i32,
            allocator<__tree_node___value_type_i32_i32_void_ptr>,
            allocator<__tree_node___value_type_i32_i32_void_ptr>,
        >(unique_ptr_cba8::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_4a4a(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_39ed7<*mut i32>,
    ) -> unique_ptr_cba8 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_i32_i32_void_ptr>>(this);
        let mut h = unique_ptr_cba8::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at___tree_node___value_type_i32_i32_void_ptr_ptr::<
            allocator<__tree_node___value_type_i32_i32_void_ptr>,
            allocator<__tree_node___value_type_i32_i32_void_ptr>,
        >(unique_ptr_cba8::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_1548(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*mut i32>,
        __args_3: __Cr_tuple_39ed7<*const i32>,
    ) -> unique_ptr_cba8 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_i32_i32_void_ptr>>(this);
        let mut h = unique_ptr_cba8::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_i32_i32_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0ede(unique_ptr_cba8::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___erase_unique_i32_i32_ref_2222_04047(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::__Cr_find_i32_ref_1259_f8919(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<__value_type<i32, i32>, __tree_node___value_type_i32_i32_void_ptr>(
            i,
            Self::end::<__tree_node___value_type_i32_i32_void_ptr>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node___value_type_i32_i32_void_ptr>(
            this,
            __tree_const_iterator_5da7::__Cr_new_T_f762f(i),
        );
        1
    }

    pub unsafe fn __Cr___count_unique_i32_i32_ref_const_2244_e95d2(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<__tree_node___value_type_i32_i32_void_ptr>(this);
        let comp = __lazy_synth_three_way_comparator_8186::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_8186::__Cr_call_i32_ref_T_const_efca1(
                &raw const comp,
                *__k,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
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
                return 1;
            }
        }
        0
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __emplace_unique_d65e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f4c3, bool> {
        __try_key_extraction_i32_Lambda_2e2f(
            __tree_b927___emplace_unique_d65e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b927___emplace_unique_d65e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_0cba(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f4c3, bool> {
        __try_key_extraction_i32_Lambda_1767(
            __tree_b927___emplace_unique_0cba_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b927___emplace_unique_0cba_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __Cr_clear_28d6d(this: *mut Self) {
        Self::__Cr_destroy_T_17f5d(
            this,
            Self::__root::<__Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>>(this),
        );
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high_pair_const_CrashKeyId_string_ref(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair_const_i32_string,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this)).call_pair_const_CrashKeyId_string_ref(
                    __v,
                    __Cr___tree_node_c55ed::<__value_type_i32_string, pair_const_i32_string>::__get_value(nd),
                ) {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                        >((*nd).base.base.__left_);
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                    >((*nd).base.__right_);
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __construct_node_4ee0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut i32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_db01_cdb01 {
        let na = Self::__node_alloc::<allocator_d23a>(this);
        let mut h = __Cr_unique_ptr_db01_cdb01::new_T_T_176(
            allocator_traits::<allocator_d23a>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_d23a>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6e01(__Cr_unique_ptr_db01_cdb01::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_db01_cdb01::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_const_CrashKeyId_string(
        this: *mut Self,
        __args: *mut pair_const_i32_string,
    ) -> __Cr_unique_ptr_db01_cdb01 {
        let na = Self::__node_alloc::<allocator_d23a>(this);
        let mut h = __Cr_unique_ptr_db01_cdb01::new_T_T_176(
            allocator_traits::<allocator_d23a>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_d23a>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_08b4(__Cr_unique_ptr_db01_cdb01::op_deref(&raw const h), *na, __args);
        (*__Cr_unique_ptr_db01_cdb01::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __emplace_multi_pair_const_CrashKeyId_string(
        this: *mut Self,
        __args: *mut pair_const_i32_string,
    ) -> __tree_iterator_f4c3 {
        let mut h = Self::__construct_node_pair_const_CrashKeyId_string(this, __args);
        let _h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child = Self::__find_leaf_high_pair_const_CrashKeyId_string_ref(
            this,
            &raw mut parent,
            __Cr___tree_node_c55ed::<__value_type_i32_string, pair_const_i32_string>::__get_value(
                __Cr_unique_ptr_db01_cdb01::__Cr_op_arrow_const_1ffd7(&raw const h),
            ),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                __tree_node_base_void_ptr,
            >(__Cr_unique_ptr_db01_cdb01::__Cr_get_const_01239(&raw const h)),
        );
        __tree_iterator_f4c3::new_T(__Cr___static_fancy_pointer_cast_T_245_ec713::<
            __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
        >(__Cr_unique_ptr_db01_cdb01::release(&raw mut h)))
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __emplace_unique_a656(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5447, bool> {
        __try_key_extraction_i32_Lambda_8e8d(
            __tree_0a7e___emplace_unique_a656_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_0a7e___emplace_unique_a656_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_MoveOnlyType_i32(
        this: *mut Self,
        __args: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> pair<__tree_iterator_5447, bool> {
        __try_key_extraction_i32_Lambda_331e(
            __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __Cr___find_equal_i32_i32_ref_1944_6488f(
        this: *mut Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<
            __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
        >(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<i32, MoveOnlyType<i32>>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_5a9e::__Cr_new_T_3d827(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_5a9e::__Cr_call_i32_ref_T_const_d1411(&raw const comp, *__v, __Cr___tree_node_51565::<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                >((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_4f64(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const i32>,
        __args_3: __Cr_tuple_ae173,
    ) -> unique_ptr_cbc0 {
        let na = Self::__node_alloc::<allocator_e7c9>(this);
        let mut h = unique_ptr_cbc0::new_T_T_176(
            allocator_traits::<allocator_e7c9>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_e7c9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8116(unique_ptr_cbc0::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_cbc0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_MoveOnlyType_i32(
        this: *mut Self,
        __args: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> unique_ptr_cbc0 {
        let na = Self::__node_alloc::<allocator_e7c9>(this);
        let mut h = unique_ptr_cbc0::new_T_T_176(
            allocator_traits::<allocator_e7c9>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_e7c9>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_060e(unique_ptr_cbc0::op_deref(&raw const h), *na, __args);
        (*unique_ptr_cbc0::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_Constant(
        this: *mut Self,
        __args: *mut pair<i32, Constant>,
    ) -> pair<__tree_iterator_e4d2, bool> {
        __try_key_extraction_i32_Lambda_3a27(
            __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_i32_ref_const_1267_1356f(
        this: *const Self,
        __key: *const i32,
    ) -> __tree_const_iterator_8b6e {
        let mut parts = Self::__Cr___find_equal_i32_i32_ref_const_1437_bc57a(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node_caf4>(this);
        }
        __tree_const_iterator_8b6e::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_caf4,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i32_i32_ref_const_1437_bc57a(
        this: *const Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_i32_ref_1944_140f9(this as *mut Self, __v)
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __emplace_unique_2381(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_988f, bool> {
        __try_key_extraction_string_Lambda_697c(
            __tree_dd3b___emplace_unique_2381_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_dd3b___emplace_unique_2381_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> pair<__tree_iterator_988f, bool> {
        __try_key_extraction_string_Lambda_ecb6(
            __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_d9da(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_039c {
        let na = Self::__node_alloc::<allocator_ef50>(this);
        let mut h = unique_ptr_039c::new_T_T_176(
            allocator_traits::<allocator_ef50>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ef50>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1312(unique_ptr_039c::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> unique_ptr_039c {
        let na = Self::__node_alloc::<allocator_ef50>(this);
        let mut h = unique_ptr_039c::new_T_T_176(
            allocator_traits::<allocator_ef50>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_ef50>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6832(unique_ptr_039c::op_deref(&raw const h), *na, __args);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair<__tree_iterator_7924, bool> {
        __try_key_extraction_string_Lambda_d307(
            __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> unique_ptr_3ef1 {
        let na = Self::__node_alloc::<allocator_3e41>(this);
        let mut h = unique_ptr_3ef1::new_T_T_176(
            allocator_traits::<allocator_3e41>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_3e41>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_aa4f(unique_ptr_3ef1::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_3ef1::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __emplace_unique_e345(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        __try_key_extraction_string_Lambda_4423(
            __tree_5310___emplace_unique_e345_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_5310___emplace_unique_e345_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_d303(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_cd7f_7cd7f {
        let na = Self::__node_alloc::<allocator_4e6e>(this);
        let mut h = __Cr_unique_ptr_cd7f_7cd7f::new_T_T_176(
            allocator_traits::<allocator_4e6e>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_4e6e>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_0a61(__Cr_unique_ptr_cd7f_7cd7f::op_deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*__Cr_unique_ptr_cd7f_7cd7f::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __Cr___count_unique_string_string_ref_const_2244_a4356(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> usize {
        let mut rt_ =
            Self::__root::<__Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>>(this);
        let comp = __lazy_synth_three_way_comparator_6095::__Cr_new_T_3d827(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_6095::__Cr_call_string_ref_T_const_45755(
                &raw const comp,
                __k,
                __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                >((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                >((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_dc5d {
    #[inline]
    pub unsafe fn __emplace_unique_fca6(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e863, bool> {
        __try_key_extraction_u32_Lambda_e30d(
            __tree_dc5d___emplace_unique_fca6_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_dc5d___emplace_unique_fca6_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __emplace_unique_7b15(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const usize>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5d76, bool> {
        __try_key_extraction_usize_Lambda_8056(
            __tree_cd45___emplace_unique_7b15_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_cd45___emplace_unique_7b15_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_09e0(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut usize>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5d76, bool> {
        __try_key_extraction_usize_Lambda_8c02(
            __tree_cd45___emplace_unique_09e0_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_cd45___emplace_unique_09e0_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_55b0(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*const usize>,
        __args_3: __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_6153_26153 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_usize_bool_void_ptr>>(this);
        let mut h = __Cr_unique_ptr_6153_26153::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_usize_bool_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_usize_bool_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2a0a(__Cr_unique_ptr_6153_26153::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*__Cr_unique_ptr_6153_26153::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_cd20(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: __Cr_tuple_39ed7<*mut usize>,
        __args_3: __Cr_tuple_ae173,
    ) -> __Cr_unique_ptr_6153_26153 {
        let na = Self::__node_alloc::<allocator<__tree_node___value_type_usize_bool_void_ptr>>(this);
        let mut h = __Cr_unique_ptr_6153_26153::new_T_T_176(
            allocator_traits::<allocator<__tree_node___value_type_usize_bool_void_ptr>>::__Cr_allocate_T_usize_1ae15(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node___value_type_usize_bool_void_ptr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2307(__Cr_unique_ptr_6153_26153::op_deref(&raw const h), *na, __args, __args_2, __args_3);
        (*__Cr_unique_ptr_6153_26153::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __emplace_unique_e714(
        this: *mut Self,
        __args: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> pair<__tree_iterator_ae44, bool> {
        __try_key_extraction_usize_Lambda_76ef(
            __tree_36c3___emplace_unique_e714_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_36c3___emplace_unique_e714_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType<usize>,
    ) -> pair<__tree_iterator_ae44, bool> {
        __try_key_extraction_usize_Lambda_7bb9(
            __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_9622(
        this: *mut Self,
        __args: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> unique_ptr_cbb3 {
        let na = Self::__node_alloc::<allocator_94d0>(this);
        let mut h = unique_ptr_cbb3::new_T_T_176(
            allocator_traits::<allocator_94d0>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_94d0>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8727(unique_ptr_cbb3::op_deref(&raw const h), *na, __args);
        (*unique_ptr_cbb3::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: usize,
        __args_2: *mut MoveOnlyType<usize>,
    ) -> unique_ptr_cbb3 {
        let na = Self::__node_alloc::<allocator_94d0>(this);
        let mut h = unique_ptr_cbb3::new_T_T_176(
            allocator_traits::<allocator_94d0>::__Cr_allocate_T_usize_1ae15(na, 1),
            __tree_node_destructor::<allocator_94d0>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_e6b8(unique_ptr_cbb3::op_deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_cbb3::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __emplace_unique_49ca(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_0c80, bool> {
        __try_key_extraction_311d(
            __tree_461a___emplace_unique_49ca_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_461a___emplace_unique_49ca_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __emplace_unique_MachineRepresentation_i32_ref(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> pair<__tree_iterator_a877, bool> {
        __try_key_extraction_abd0(
            __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_3453(
        this: *mut Self,
        mut __first: *const pair<u8, i32>,
        __last: *const pair<u8, i32>,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node_1bd3>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_node_base_void_ptr>(
                    unique_ptr_d67b::release(
                        &mut rt::scoped(Self::__Cr___construct_node_T_2042_24ff5(this, *__first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1bd3>(
            __tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_node_base_void_ptr>(
                Self::__root::<__tree_node_1bd3>(this),
            )),
        );
        while __first != __last {
            __try_key_extraction_069b(
                __tree_5dee___insert_range_unique_3453_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_5dee___insert_range_unique_3453_Lambda_1202 {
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
    pub unsafe fn find_MachineRepresentation(
        this: *mut Self,
        __key: *const MachineRepresentation,
    ) -> __tree_iterator_a877 {
        let mut parts = Self::__find_equal_MachineRepresentation(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_1bd3>(this);
        }
        __tree_iterator_a877::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_1bd3,
        >(*match_))
    }

    pub unsafe fn __find_equal_MachineRepresentation(
        this: *mut Self,
        __v: *const MachineRepresentation,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_1bd3>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent =
            __Cr___as_transparent_T_47_711c7::<MachineRepresentation, i32>(*Self::__Cr_value_comp_675a7(this));
        let comp = __lazy_synth_three_way_comparator_b5b6::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_b5b6::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_1bd3::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, u8>::__Cr___less_const_b6587(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_1bd3,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1bd3>(
                    (*nd).base.__left_,
                );
            } else if __lazy_compare_result::<__Cr_less_8c751, u8>::__Cr___greater_const_9eaf5(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_1bd3,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1bd3>(
                    (*nd).__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __emplace_unique_963e(
        this: *mut Self,
        __args: *mut pair<InstructionOperand, u8>,
    ) -> pair<__tree_iterator_b2cb, bool> {
        __try_key_extraction_6f8d(
            __tree_eda1___emplace_unique_963e_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_eda1___emplace_unique_963e_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_InstructionOperand_ref_1259_1f4dc(
        this: *mut Self,
        __key: *const InstructionOperand,
    ) -> __tree_iterator_b2cb {
        let mut parts = Self::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_d96c8(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node_4573>(this);
        }
        __tree_iterator_b2cb::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_4573,
        >(*match_))
    }

    pub unsafe fn __Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_d96c8(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_4573>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __lazy_synth_three_way_comparator_dc40::__Cr_new_T_c446b(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_dc40::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node_4573::__get_value(nd),
            );
            if __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__Cr___less_const_0208d(
                &raw const comp_res,
            ) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4573,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4573>(
                    (*nd).base.base.__left_,
                );
            } else if __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__Cr___greater_const_8f332(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_4573,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4573>(
                    (*nd).base.__right_,
                );
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4573, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __emplace_unique_a716(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut InterpreterState_Key>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_42c5, bool> {
        __try_key_extraction_Key_Lambda_83ab(
            __tree_2a69___emplace_unique_a716_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_2a69___emplace_unique_a716_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_Key_Key_ref_1259_2e5e2(
        this: *mut Self,
        __key: *const InterpreterState_Key,
    ) -> __tree_iterator_42c5 {
        let mut parts = Self::__Cr___find_equal_Key_Key_ref_1944_cc640(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__tree_node___value_type_Key_Key_void_ptr>(this);
        }
        __tree_iterator_42c5::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_Key_Key_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn find_Key_const(this: *const Self, __key: *const InterpreterState_Key) -> __tree_const_iterator_17de {
        let mut parts = Self::__find_equal_Key_const(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const::<__tree_node___value_type_Key_Key_void_ptr>(this);
        }
        __tree_const_iterator_17de::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_Key_Key_void_ptr,
        >(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_Key_const(
        this: *const Self,
        __v: *const InterpreterState_Key,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_Key_Key_ref_1944_cc640(this as *mut Self, __v)
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node___value_type_Key_Key_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __tree_node___value_type_Key_Key_void_ptr,
        __construct: __tree_2a69___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_Key_Key_void_ptr>();
        }
        let mut new_node = __tree_2a69___copy_construct_tree_Lambda::call_pair_const_Key_Key_ref(
            &raw const __construct,
            __tree_node___value_type_Key_Key_void_ptr::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left =
            <__Cr_unique_ptr_b539b<__tree_node___value_type_Key_Key_void_ptr, __tree_2a69___tree_deleter>>::new_T_T_176(
                Self::__construct_from_tree_Lambda___tree_node___value_type_Key_Key_void_ptr_ptr(
                    this,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_node___value_type_Key_Key_void_ptr,
                    >((*__src).base.__left_),
                    __construct,
                ),
                __tree_2a69___tree_deleter::new(this as *mut allocator<__tree_node___value_type_Key_Key_void_ptr>),
            );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda___tree_node___value_type_Key_Key_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __tree_node___value_type_Key_Key_void_ptr,
            >((*__src).__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_d00f::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node___value_type_Key_Key_void_ptr,
            __tree_node_base_void_ptr,
        >(<__Cr_unique_ptr_b539b<
            __tree_node___value_type_Key_Key_void_ptr,
            __tree_2a69___tree_deleter,
        >>::release(&raw mut left));
        (*new_node_ptr).__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node___value_type_Key_Key_void_ptr,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node___value_type_Key_Key_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node___value_type_Key_Key_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node___value_type_Key_Key_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __tree_node___value_type_Key_Key_void_ptr,
    ) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        Self::__construct_from_tree_Lambda___tree_node___value_type_Key_Key_void_ptr_ptr(
            this,
            __src,
            __tree_2a69___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn ctor___tree_2a69_ref(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::new();
        _ = allocator_traits::<allocator<__tree_node___value_type_Key_Key_void_ptr>>::select_on_container_copy_construction(*Self::__node_alloc_const::<allocator<__tree_node___value_type_Key_Key_void_ptr>>(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node___value_type_Key_Key_void_ptr,
            __tree_node_base_void_ptr,
        >(Self::__copy_construct_tree___tree_node___value_type_Key_Key_void_ptr_ptr(
            this,
            Self::__root::<__tree_node___value_type_Key_Key_void_ptr>(__t),
        ));
        (*Self::__root::<__tree_node___value_type_Key_Key_void_ptr>(this)).__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_end_node___tree_node_base_void_ptr_ptr,
        >(__tree_min((*Self::__end_node(this)).__left_));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __Cr___find_equal_Key_Key_ref_1944_cc640(
        this: *mut Self,
        __v: *const InterpreterState_Key,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node___value_type_Key_Key_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_711c7::<InterpreterState_Key, InterpreterState_Key>(
            *Self::__Cr_value_comp_675a7(this),
        );
        let comp = __lazy_synth_three_way_comparator_9876::__Cr_new_T_c446b(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_9876::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __v,
                __tree_node___value_type_Key_Key_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, InterpreterState_Key>::__Cr___less_const_8addc(
                &raw const comp_res,
            ) {
                if (*nd).base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_Key_Key_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_Key_Key_void_ptr,
                >((*nd).base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, InterpreterState_Key>::__Cr___greater_const_347e7(
                &raw const comp_res,
            ) {
                if (*nd).__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node___value_type_Key_Key_void_ptr,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).__right_,
                    );
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __tree_node___value_type_Key_Key_void_ptr,
                >((*nd).__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node___value_type_Key_Key_void_ptr, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___erase_unique_Key_Key_ref_2222_2d59f(
        this: *mut Self,
        __k: *const InterpreterState_Key,
    ) -> usize {
        let i = Self::__Cr_find_Key_Key_ref_1259_2e5e2(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<
            __value_type<InterpreterState_Key, InterpreterState_Key>,
            __tree_node___value_type_Key_Key_void_ptr,
        >(i, Self::end::<__tree_node___value_type_Key_Key_void_ptr>(this))
        {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__tree_node___value_type_Key_Key_void_ptr>(
            this,
            __tree_const_iterator_17de::__Cr_new_T_f762f(i),
        );
        1
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __emplace_unique_3ea4(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut u32>,
        __args_3: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_33c5, bool> {
        __try_key_extraction_ShuffleKey_4a5a(
            __tree_b22f___emplace_unique_3ea4_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_b22f___emplace_unique_3ea4_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_8460(
        this: *mut Self,
        mut __first: *const pair_const_ShuffleKey_6bb4,
        __last: *const pair_const_ShuffleKey_6bb4,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>>(this).is_null() {
            Self::__insert_node_at(this, Self::__end_node(this), &raw mut (*Self::__end_node(this)).__left_, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>, __tree_node_base_void_ptr>(unique_ptr_0361::release(&mut rt::scoped(Self::__Cr___construct_node_T_2042_47f9f(this, __first)).0)));
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
        >(this))));
        while __first != __last {
            __try_key_extraction_ShuffleKey_b242(
                __tree_b22f___insert_range_unique_8460_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_b22f___insert_range_unique_8460_Lambda_1202 {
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
    pub unsafe fn find_ShuffleKey(this: *mut Self, __key: *const ShuffleKey) -> __tree_iterator_33c5 {
        let mut parts = Self::__Cr___find_equal_T_1944_f13dd(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<
                __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
            >(this);
        }
        __tree_iterator_33c5::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
        >(*match_))
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_string_ref_1076_47733(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        __try_key_extraction_string_Lambda_Lambda_string(
            __tree_string_0721___emplace_unique_string_Lambda_1078 { this_: this, _of: std::marker::PhantomData },
            __tree_string_0721___emplace_unique_string_Lambda_1090 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_402a(
        this: *mut Self,
        mut __first: __tree_const_iterator_string_3d7e,
        __last: __tree_const_iterator_string_3d7e,
    ) {
        if __Cr_op_eq_T_T_750d1::<basic_string<i8>, __tree_node_string_void_ptr>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_string_void_ptr>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    unique_ptr_23fa::release(
                        &mut rt::scoped(Self::__Cr___construct_node_string_ref_2042_a72ef(
                            this,
                            __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const __first),
                        ))
                        .0,
                    ),
                ),
            );
            __tree_const_iterator_string_3d7e::op_inc(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_string_void_ptr,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_string_void_ptr,
            __tree_node_base_void_ptr,
        >(Self::__root::<__tree_node_string_void_ptr>(this))));
        while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(__first, __last) {
            __try_key_extraction_string_Lambda_Lambda_string_ref(
                __tree_string_0721___insert_range_unique_402a_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_string_0721___insert_range_unique_402a_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const __first),
            );
            __tree_const_iterator_string_3d7e::op_inc(&raw mut __first);
        }
    }

    pub unsafe fn __Cr___find_equal_string_string_ref_1944_5a46b(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__tree_node_string_void_ptr>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __lazy_synth_three_way_comparator_LengthThenLex_string_string::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_LengthThenLex_string_string::call(
                &raw const comp,
                __v,
                __tree_node_string_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_LengthThenLex_string_string::__Cr___less_const_55cad(&raw const comp_res) {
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
            } else if __lazy_compare_result_LengthThenLex_string_string::__Cr___greater_const_7cf7e(&raw const comp_res)
            {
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

    pub unsafe fn erase___tree_const_iterator_string_3d7e(
        this: *mut Self,
        __p: __tree_const_iterator_string_3d7e,
    ) -> __tree_iterator_string_d3f1 {
        let np = __tree_const_iterator_string_3d7e::__get_np(&raw const __p);
        let r = Self::__Cr___remove_node_pointer_T_9e139::<__tree_node_string_void_ptr>(this, np);
        let na = Self::__node_alloc::<allocator<__tree_node_string_void_ptr>>(this);
        allocator_traits::<allocator<__tree_node_string_void_ptr>>::destroy_string_ptr(
            *na,
            __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const __p) as *mut basic_string<i8>,
        );
        allocator_traits::<allocator<__tree_node_string_void_ptr>>::__Cr_deallocate_T_T_usize_3a201(na, np, 1);
        r
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ref(this: *mut Self, __args: *const u8) -> pair<__tree_iterator_u8_07f8, bool> {
        __try_key_extraction_u8_Lambda_Lambda_u8_ref(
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

    pub unsafe fn __Cr___find_equal_u8_u8_ref_1944_5fac1(
        this: *mut Self,
        __v: *const u8,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_51565<u8>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_u8_u8::call_u8_ref(
                *__v,
                *<__Cr___tree_node_51565<u8>>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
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
            } else if comp_res.__Cr___greater_const_16437() {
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

impl __tree_u32_less_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(this: *mut Self, __args: *mut u32) -> pair<__tree_iterator_u32_7c70, bool> {
        __try_key_extraction_u32_Lambda_Lambda_u32(
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __emplace_unique_u64_ref(
        this: *mut Self,
        __args: *const u64,
    ) -> pair<__tree_iterator_u64_778a, bool> {
        __try_key_extraction_u64_Lambda_Lambda_u64_ref(
            __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_u64(
        this: *mut Self,
        __v: *const u64,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<u64, u64>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_u64_u64::call_u64_ref(
                *__v,
                *__Cr___tree_node_c55ed::<u64, u64>::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<u64, u64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<u64, u64>,
                >((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<u64, u64>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<u64, u64>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<u64, u64>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_usize_usize_ref_1076_3e2a5(
        this: *mut Self,
        __args: *mut usize,
    ) -> pair<__tree_iterator_usize_c8e3, bool> {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528(
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_const_usize_ptr_const_usize_ptr(
        this: *mut Self,
        mut __first: *const usize,
        __last: *const usize,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<usize, usize>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<usize, usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_242f::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_0119b(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<usize, usize>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<usize, usize>,
            __tree_node_base_void_ptr,
        >(Self::__root::<__Cr___tree_node_c55ed<usize, usize>>(this))));
        while __first != __last {
            __try_key_extraction_usize_Lambda_Lambda_usize_ref(__tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186 { this_: this, __max_node: &raw mut max_node, _of: std::marker::PhantomData }, __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202 { this_: this, __max_node: &raw mut max_node, _of: std::marker::PhantomData }, __first);
            __first = __first.add(1);
        }
    }

    pub unsafe fn __Cr___erase_unique_usize_usize_ref_2222_70ca2(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_usize(this, __k);
        if __Cr_op_eq_T_T_e4bd9::<usize, __Cr___tree_node_c55ed<usize, usize>>(
            i,
            Self::end::<__Cr___tree_node_c55ed<usize, usize>>(this),
        ) {
            return 0;
        }
        Self::__Cr_erase_T_fe707::<__Cr___tree_node_c55ed<usize, usize>>(
            this,
            __tree_const_iterator_usize_1501::__Cr_new_T_f762f(i),
        );
        1
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __emplace_unique_u16_ref_u16_ref_1076(
        this: *mut Self,
        __args: *const u16,
    ) -> pair<__tree_iterator_u16_be7a, bool> {
        __try_key_extraction_u16_Lambda_Lambda_u16_ref(
            __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090_396be {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __emplace_unique_Tagged_Smi(
        this: *mut Self,
        __args: *mut Tagged_Smi,
    ) -> pair<__tree_iterator_Tagged_Smi_4960, bool> {
        __try_key_extraction_Tagged_Smi_afeb(
            __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __find_equal_Tagged_Smi(
        this: *mut Self,
        __v: *const Tagged_Smi,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __Cr___as_transparent_T_47_66c33::<Tagged_Smi>(*Self::__Cr_value_comp_675a7(this));
        let comp =
            __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, Tagged_Smi>::new(&raw const transparent);
        loop {
            let comp_res = __Cr___lazy_synth_three_way_comparator_e8545::<__Cr_less_8c751, Tagged_Smi>::call(
                &raw const comp,
                __v,
                __Cr___tree_node_c55ed::<Tagged_Smi, Tagged_Smi>::__get_value(nd),
            );
            if __lazy_compare_result::<__Cr_less_8c751, Tagged_Smi>::__Cr___less_const_a4ff9(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.base.__left_,
                    );
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
                >((*nd).base.base.__left_);
            } else if __lazy_compare_result::<__Cr_less_8c751, Tagged_Smi>::__Cr___greater_const_0eb2a(
                &raw const comp_res,
            ) {
                if (*nd).base.__right_.is_null() {
                    return pair::<
                        *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                        *mut *mut __tree_node_base_void_ptr,
                    >::__Cr_new_T_T_155_a811d(
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd),
                        &raw mut (*nd).base.__right_,
                    );
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
                >((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __emplace_unique_InstructionOperand_ref(
        this: *mut Self,
        __args: *const InstructionOperand,
    ) -> pair<__tree_iterator_9011, bool> {
        __try_key_extraction_2978(
            __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr_find_InstructionOperand_InstructionOperand_ref_1259_00e08(
        this: *mut Self,
        __key: *const InstructionOperand,
    ) -> __tree_iterator_9011 {
        let mut parts = Self::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_dda7d(this, __key);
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

    pub unsafe fn __Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_dda7d(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<CompareOperandModuloType, InstructionOperand>::new(
            transparent,
        );
        loop {
            let comp_res =
                __Cr___lazy_synth_three_way_comparator_e8545::<CompareOperandModuloType, InstructionOperand>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<InstructionOperand, InstructionOperand>::__get_value(nd),
                );
            if __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__Cr___less_const_0208d(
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
            } else if __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__Cr___greater_const_8f332(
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
}

impl __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_f64_ref(
        this: *const Self,
        __key: *const f64,
        __args2: *const f64,
    ) -> pair<__tree_iterator_f64_cf1f, bool> {
        let mut parts = __tree_f64_less_f64_allocator_f64::__find_equal_f64((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<f64, f64>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f64_less_f64_allocator_f64::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_f64_less_f64_allocator_f64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<f64, f64>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d316::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_d316::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f64_cf1f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f64_cf1f::new_T(r), inserted)
    }
}

impl __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_f32_ref(
        this: *const Self,
        __key: *const f32,
        __args2: *const f32,
    ) -> pair<__tree_iterator_f32_0d29, bool> {
        let mut parts = __tree_f32_less_f32_allocator_f32::__find_equal_f32((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<f32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f32_less_f32_allocator_f32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_f32_less_f32_allocator_f32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<f32>, __tree_node_base_void_ptr>(
                    unique_ptr_3676::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_3676::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f32_0d29, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f32_0d29::new_T(r), inserted)
    }
}

impl __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_3de6c(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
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

impl __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_a020b(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        let mut parts = __tree_i32_less_i32_b11c::__Cr___find_equal_i32_ref_1944_467c9((*this).this_, __key);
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
            let mut h = __tree_i32_less_i32_b11c::__construct_node_i32_ref_i32_ref_2042((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_i32_less_i32_b11c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_5aa9::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_5aa9::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i32_4dcd, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i32_4dcd::new_T(r), inserted)
    }
}

impl __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i64_ref(
        this: *const Self,
        __key: *const i64,
        __args2: *const i64,
    ) -> pair<__tree_iterator_i64_2685, bool> {
        let mut parts = __tree_i64_less_i64_allocator_i64::__find_equal_i64((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<i64, i64>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_i64_less_i64_allocator_i64::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_i64_less_i64_allocator_i64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<i64, i64>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_01a6::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_01a6::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i64_2685, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i64_2685::new_T(r), inserted)
    }
}

impl __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_isize_ref_isize_ref_const_f5847(
        this: *const Self,
        __key: *const isize,
        __args2: *const isize,
    ) -> pair<__tree_iterator_isize_eb40, bool> {
        let mut parts =
            __tree_isize_less_isize_allocator_isize::__Cr___find_equal_isize_isize_ref_1944_eeebf((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<isize, isize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_isize_less_isize_allocator_isize::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_isize_less_isize_allocator_isize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<isize, isize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f89a::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f89a::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_isize_eb40, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_isize_eb40::new_T(r), inserted)
    }
}

impl __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_isize_ref_isize_ref_const_36354(
        this: *const Self,
        __key: *const isize,
        __args2: *mut isize,
    ) -> pair<__tree_iterator_isize_eb40, bool> {
        let mut parts =
            __tree_isize_less_isize_allocator_isize::__Cr___find_equal_isize_isize_ref_1944_eeebf((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<isize, isize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h =
                __tree_isize_less_isize_allocator_isize::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_isize_less_isize_allocator_isize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<isize, isize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f89a::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f89a::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_isize_eb40, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_isize_eb40::new_T(r), inserted)
    }
}

impl __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_RuneRange_ref_RuneRange_ref_const_f3d37(
        this: *const Self,
        __key: *const RuneRange,
        __args2: *const RuneRange,
    ) -> pair<__tree_iterator_RuneRange_33a8, bool> {
        let mut parts = __tree_RuneRange_8d85::__find_equal_RuneRange((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RuneRange>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_RuneRange_8d85::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_RuneRange_8d85::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<RuneRange>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_34e0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_34e0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_RuneRange_33a8, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_RuneRange_33a8::new_T(r),
            inserted,
        )
    }
}

impl __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_RuneRange_ref_RuneRange_ref_const_e3cef(
        this: *const Self,
        __key: *const RuneRange,
        __args2: *mut RuneRange,
    ) -> pair<__tree_iterator_RuneRange_33a8, bool> {
        let mut parts = __tree_RuneRange_8d85::__find_equal_RuneRange((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<RuneRange>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_RuneRange_8d85::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_RuneRange_8d85::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<RuneRange>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_34e0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_34e0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_RuneRange_33a8, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_RuneRange_33a8::new_T(r),
            inserted,
        )
    }
}

impl __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i16_ref(
        this: *const Self,
        __key: *const i16,
        __args2: *const i16,
    ) -> pair<__tree_iterator_i16_fd76, bool> {
        let mut parts = __tree_i16_less_i16_allocator_i16::__find_equal_i16((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<i16>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_i16_less_i16_allocator_i16::__Cr___construct_node_T_2042_db0f1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_i16_less_i16_allocator_i16::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i16>, __tree_node_base_void_ptr>(
                    unique_ptr_0702::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_0702::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i16_fd76, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i16_fd76::new_T(r), inserted)
    }
}

impl __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i8_ref(
        this: *const Self,
        __key: *const i8,
        __args2: *const i8,
    ) -> pair<__tree_iterator_i8_f7c6, bool> {
        let mut parts = __tree_i8_less_i8_allocator_i8::__find_equal_i8((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<i8>>(
            *child,
        );
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_i8_less_i8_allocator_i8::__Cr___construct_node_T_2042_db0f1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_i8_less_i8_allocator_i8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i8>, __tree_node_base_void_ptr>(
                    __Cr_unique_ptr_cc60_ccc60::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = __Cr_unique_ptr_cc60_ccc60::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_i8_f7c6, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_i8_f7c6::new_T(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_i32_ref_const_0ec9f(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
        __args2_3: *const i32,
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
            let mut h = __tree_b4ae::__construct_node_i32_ref_i32_ref((*this).this_, *__args2, *__args2_3);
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

impl __tree_b4ae___emplace_unique_1a62_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_90879(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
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
            let mut h = __tree_b4ae::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_74e47(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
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

impl __tree_b4ae___emplace_unique_8a04_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_4c552(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_39ed7<*mut i32>,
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
            let mut h = __tree_b4ae::__construct_node_4a4a((*this).this_, __args2, *__args2_3, *__args2_4);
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

impl __tree_b4ae___emplace_unique_1cb6_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_c02d9(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_39ed7<*const i32>,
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
            let mut h = __tree_b4ae::__construct_node_1548((*this).this_, __args2, *__args2_3, *__args2_4);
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

impl __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_i32_ref_const_8ff4c(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_3: *mut i32,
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
            let mut h = __tree_b4ae::__Cr___construct_node_T_T_2042_b5b7b((*this).this_, *__args2, *__args2_3);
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

impl __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_pair_const_i32_i32_ref_const_95438(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, i32>,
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
            let mut h = __tree_b4ae::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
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

impl __tree_b927___emplace_unique_d65e_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_10a9d(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f4c3, bool> {
        let mut parts = __tree_b927::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b927::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_13201(
                (*this).this_,
                __args2,
                __args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_b927::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_db01_cdb01::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_db01_cdb01::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f4c3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f4c3::new_T(r), inserted)
    }
}

impl __tree_b927___emplace_unique_0cba_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_6a741(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut i32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_f4c3, bool> {
        let mut parts = __tree_b927::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b927::__construct_node_4ee0((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_b927::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_i32_string, pair_const_i32_string>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_db01_cdb01::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_db01_cdb01::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_f4c3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_f4c3::new_T(r), inserted)
    }
}

impl __tree_0a7e___emplace_unique_a656_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_87386(
        this: *const Self,
        __key: *const i32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const i32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5447, bool> {
        let mut parts = __tree_0a7e::__Cr___find_equal_i32_i32_ref_1944_6488f((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0a7e::__construct_node_4f64((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_0a7e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cbc0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cbc0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5447, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5447::new_T(r), inserted)
    }
}

impl __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_const_i32_MoveOnlyType_i32_ref_con(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> pair<__tree_iterator_5447, bool> {
        let mut parts = __tree_0a7e::__Cr___find_equal_i32_i32_ref_1944_6488f((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0a7e::__construct_node_pair_const_i32_MoveOnlyType_i32((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_0a7e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<__value_type_i32_MoveOnlyType_i32, pair_const_i32_MoveOnlyType_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cbc0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cbc0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5447, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5447::new_T(r), inserted)
    }
}

impl __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_i32_Constant_ref_const(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, Constant>,
    ) -> pair<__tree_iterator_e4d2, bool> {
        let mut parts = __tree_ec7b::__Cr___find_equal_i32_ref_1944_140f9((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_caf4>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_ec7b::__Cr___construct_node_T_2042_5c5b1((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_ec7b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_caf4, __tree_node_base_void_ptr>(
                    unique_ptr_da7d::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_da7d::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e4d2, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e4d2::new_T(r), inserted)
    }
}

impl __tree_adff___emplace_unique_pair_string_Value_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_string_Value_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_Value,
    ) -> pair<__tree_iterator_5292, bool> {
        let mut parts = __tree_adff::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_adff::__construct_node_pair_string_Value((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_adff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_a692::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_a692::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5292, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5292::new_T(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_2381_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_24d63(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_988f, bool> {
        let mut parts = __tree_dd3b::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dd3b::__construct_node_d9da((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_039c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_988f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_988f::new_T(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_i32_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_i32,
    ) -> pair<__tree_iterator_988f, bool> {
        let mut parts = __tree_dd3b::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dd3b::__construct_node_pair_const_string_i32((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_039c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_988f, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_988f::new_T(r), inserted)
    }
}

impl __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_ExportSnapshot_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const basic_string<i8>,
        __args2_3: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair<__tree_iterator_7924, bool> {
        let mut parts = __tree_f6fe::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f6fe::__construct_node_string_ref_ExportSnapshot((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_f6fe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_3ef1::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_3ef1::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_7924, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_7924::new_T(r), inserted)
    }
}

impl __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_Global_Module_ref_const(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
        __args2_3: *mut Global<Module>,
    ) -> pair<__tree_iterator_9bf2, bool> {
        let mut parts = __tree_0e98::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_0e98::__construct_node_string_ref_Global_Module((*this).this_, __args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_0e98::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_983b::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_983b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9bf2, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9bf2::new_T(r), inserted)
    }
}

impl __tree_e42e___emplace_unique_7945_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_f3495(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_03f3, bool> {
        let mut parts = __tree_e42e::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e42e::__construct_node_3cac((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_e42e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_3fa0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_3fa0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_03f3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_03f3::new_T(r), inserted)
    }
}

impl __tree_e42e___emplace_unique_b86e_Lambda_1078 {
    #[inline]
    pub unsafe fn call_string_ref_pair_const_string_CapturedOperation_(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_CapturedOperation,
    ) -> pair<__tree_iterator_03f3, bool> {
        let mut parts = __tree_e42e::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_e42e::__construct_node_6094((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_e42e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_3fa0::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_3fa0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_03f3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_03f3::new_T(r), inserted)
    }
}

impl __tree_5310___emplace_unique_e345_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_990f9(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_1821, bool> {
        let mut parts = __tree_5310::__Cr___find_equal_string_ref_1944_0ce85((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5310::__construct_node_d303((*this).this_, __args2, __args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_5310::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_cd7f_7cd7f::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_cd7f_7cd7f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_1821, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_1821::new_T(r), inserted)
    }
}

impl __tree_dc5d___emplace_unique_fca6_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_36a65(
        this: *const Self,
        __key: *const u32,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_e863, bool> {
        let mut parts = __tree_dc5d::__Cr___find_equal_u32_ref_1944_76ddb((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_fa79>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_dc5d::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_f5baf(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_dc5d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_fa79, __tree_node_base_void_ptr>(
                    unique_ptr_7f6c::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_7f6c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_e863, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_e863::new_T(r), inserted)
    }
}

impl __tree_cd45___emplace_unique_7b15_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_da85b(
        this: *const Self,
        __key: *const usize,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const usize>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5d76, bool> {
        let mut parts = __tree_cd45::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_usize_bool_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_cd45::__construct_node_55b0((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_cd45::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_usize_bool_void_ptr,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_6153_26153::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_6153_26153::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5d76, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5d76::new_T(r), inserted)
    }
}

impl __tree_cd45___emplace_unique_09e0_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_4b015(
        this: *const Self,
        __key: *const usize,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut usize>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_5d76, bool> {
        let mut parts = __tree_cd45::__Cr___find_equal_usize_ref_1944_cb483((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_usize_bool_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_cd45::__construct_node_cd20((*this).this_, __args2, *__args2_3, __args2_4);
            let _h = rt::guard(&raw mut h);
            __tree_cd45::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_usize_bool_void_ptr,
                    __tree_node_base_void_ptr,
                >(__Cr_unique_ptr_6153_26153::__Cr_get_const_01239(&raw const h)),
            );
            r = __Cr_unique_ptr_6153_26153::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5d76, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5d76::new_T(r), inserted)
    }
}

impl __tree_36c3___emplace_unique_e714_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_pair_const_usize_MoveOnlyType_usize_r(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> pair<__tree_iterator_ae44, bool> {
        let mut parts = __tree_36c3::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_36c3::__construct_node_9622((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_36c3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cbb3::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cbb3::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ae44, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ae44::new_T(r), inserted)
    }
}

impl __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call_usize_ref_usize_ref_MoveOnlyType_usize_ref_cons(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut MoveOnlyType<usize>,
    ) -> pair<__tree_iterator_ae44, bool> {
        let mut parts = __tree_36c3::__Cr___find_equal_usize_ref_1944_75e4d((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_36c3::__construct_node_usize_ref_MoveOnlyType_usize((*this).this_, *__args2, __args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_36c3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_usize_MoveOnlyType_usize, pair_const_usize_MoveOnlyType_usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cbb3::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cbb3::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_ae44, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_ae44::new_T(r), inserted)
    }
}

impl __tree_461a___emplace_unique_49ca_Lambda_1078 {
    #[inline]
    pub unsafe fn call_UseCounterFeature_ref(
        this: *const Self,
        __key: *const Isolate_UseCounterFeature,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_0c80, bool> {
        let mut parts = __tree_f4a3::__Cr___find_equal_T_1944_f13dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_u32_i32_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_f4a3::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_74e47(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_f4a3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_u32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_a777::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_a777::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_0c80, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_0c80::new_T(r), inserted)
    }
}

impl __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_MachineRepresentation_ref_MachineRepresentation_64eed(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *mut MachineRepresentation,
        __args2_3: *const i32,
    ) -> pair<__tree_iterator_a877, bool> {
        let mut parts = __tree_5dee::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_1bd3>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_5dee::__Cr___construct_node_T_T_2042_b5b7b((*this).this_, *__args2, *__args2_3);
            let _h = rt::guard(&raw mut h);
            __tree_5dee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_node_base_void_ptr>(
                    unique_ptr_d67b::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_d67b::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_a877, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_a877::new_T(r), inserted)
    }
}

impl __tree_eda1___emplace_unique_963e_Lambda_1078 {
    #[inline]
    pub unsafe fn call_InstructionOperand_ref_pair_998d_ref_const(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *mut pair<InstructionOperand, u8>,
    ) -> pair<__tree_iterator_b2cb, bool> {
        let mut parts =
            __tree_eda1::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_d96c8((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_4573>(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_eda1::__Cr___construct_node_T_2042_dbad1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_eda1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_4573, __tree_node_base_void_ptr>(
                    unique_ptr_16b0::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_16b0::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_b2cb, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_b2cb::new_T(r), inserted)
    }
}

impl __tree_2a69___emplace_unique_a716_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Key_ref(
        this: *const Self,
        __key: *const InterpreterState_Key,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut InterpreterState_Key>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_42c5, bool> {
        let mut parts = __tree_2a69::__Cr___find_equal_Key_Key_ref_1944_cc640((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node___value_type_Key_Key_void_ptr,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_2a69::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_f5baf(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_2a69::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_Key_Key_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_d00f::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_d00f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_42c5, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_42c5::new_T(r), inserted)
    }
}

impl __tree_b22f___emplace_unique_3ea4_Lambda_1078 {
    #[inline]
    pub unsafe fn call_ShuffleKey_ref(
        this: *const Self,
        __key: *const ShuffleKey,
        __args2: piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut u32>,
        __args2_4: __Cr_tuple_ae173,
    ) -> pair<__tree_iterator_33c5, bool> {
        let mut parts = __tree_b22f::__Cr___find_equal_T_1944_f13dd((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_b22f::__Cr___construct_node_piecewise_construct_t_ref_T_tuple_ref_2042_f5baf(
                (*this).this_,
                __args2,
                *__args2_3,
                __args2_4,
            );
            let _h = rt::guard(&raw mut h);
            __tree_b22f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_0361::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_0361::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_33c5, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_33c5::new_T(r), inserted)
    }
}

impl __tree_string_0721___emplace_unique_string_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_4ec7d(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut basic_string<i8>,
    ) -> pair<__tree_iterator_string_d3f1, bool> {
        let mut parts = __tree_string_0721::__Cr___find_equal_string_string_ref_1944_5a46b((*this).this_, __key);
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
            let mut h = __tree_string_0721::__Cr___construct_node_string_ref_2042_c50cb((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_string_0721::__insert_node_at(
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

impl __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u8_ref(
        this: *const Self,
        __key: *const u8,
        __args2: *const u8,
    ) -> pair<__tree_iterator_u8_07f8, bool> {
        let mut parts = __tree_u8_less_u8_allocator_u8::__Cr___find_equal_u8_u8_ref_1944_5fac1((*this).this_, __key);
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

impl __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_a18ba(
        this: *const Self,
        __key: *const u32,
        __args2: *mut u32,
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

impl __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call_u64_ref(
        this: *const Self,
        __key: *const u64,
        __args2: *const u64,
    ) -> pair<__tree_iterator_u64_778a, bool> {
        let mut parts = __tree_u64_less_u64_allocator_u64::__find_equal_u64((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<u64, u64>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_u64_less_u64_allocator_u64::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_u64_less_u64_allocator_u64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<u64, u64>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_ec4c::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_ec4c::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u64_778a, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u64_778a::new_T(r), inserted)
    }
}

impl __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_85f6e(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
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

impl __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_5cce2(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
    ) -> pair<__tree_iterator_usize_c8e3, bool> {
        let mut parts = __tree_usize_less_usize_b382::__Cr___find_equal_usize_ref_1944_45287((*this).this_, __key);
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
            let mut h = __tree_usize_less_usize_b382::__construct_node_usize((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_usize_less_usize_b382::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<usize, usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f048::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f048::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_usize_c8e3, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_usize_c8e3::new_T(r), inserted)
    }
}

impl __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45 {
    #[inline]
    pub unsafe fn __Cr_call_u16_ref_u16_ref_const_9c153(
        this: *const Self,
        __key: *const u16,
        __args2: *const u16,
    ) -> pair<__tree_iterator_u16_be7a, bool> {
        let mut parts = __tree_u16_less_u16_allocator_u16::__find_equal_u16_ref((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_51565<u16>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_u16_less_u16_allocator_u16::__Cr___construct_node_T_2042_db0f1((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_u16_less_u16_allocator_u16::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<u16>, __tree_node_base_void_ptr>(
                    unique_ptr_bdbe::__Cr_get_const_01239(&raw const h),
                ),
            );
            r = unique_ptr_bdbe::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_u16_be7a, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_u16_be7a::new_T(r), inserted)
    }
}

impl __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078 {
    #[inline]
    pub unsafe fn call_Tagged_Smi_ref(
        this: *const Self,
        __key: *const Tagged_Smi,
        __args2: *mut Tagged_Smi,
    ) -> pair<__tree_iterator_Tagged_Smi_4960, bool> {
        let mut parts = __tree_Tagged_Smi_480b::__find_equal_Tagged_Smi((*this).this_, __key);
        let parent = __Cr_get_T_610_8d36b::<
            *mut __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        let mut r = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_Tagged_Smi_480b::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_Tagged_Smi_480b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<Tagged_Smi, Tagged_Smi>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cde2::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_cde2::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_Tagged_Smi_4960, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_Tagged_Smi_4960::new_T(r),
            inserted,
        )
    }
}

impl __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_InstructionOperand_ref_InstructionOperand_ref_c_05e6d(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *const InstructionOperand,
    ) -> pair<__tree_iterator_9011, bool> {
        let mut parts =
            __tree_8dbe::__Cr___find_equal_InstructionOperand_InstructionOperand_ref_1944_dda7d((*this).this_, __key);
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
            let mut h = __tree_8dbe::__Cr___construct_node_T_2042_0119b((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_8dbe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_42a6::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_42a6::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_9011, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_9011::new_T(r), inserted)
    }
}

impl __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_OpIndex_ref_const_377df(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
        let mut parts = __tree_OpIndex_6ba4::__Cr___find_equal_OpIndex_OpIndex_ref_1944_e6cac((*this).this_, __key);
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
            let mut h = __tree_OpIndex_6ba4::__Cr___construct_node_T_2042_24ff5((*this).this_, *__args2);
            let _h = rt::guard(&raw mut h);
            __tree_OpIndex_6ba4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<OpIndex>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f80f::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_f80f::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_OpIndex_7dd7, bool>::__Cr_new_T_T_155_a811d(
            __tree_iterator_OpIndex_7dd7::new_T(r),
            inserted,
        )
    }
}

impl __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
    ) -> pair<__tree_iterator_i32_4dcd, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_i32_less_i32_allocator_i32::__find_equal_i32___tree_const_iterator_i32_50d3(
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

impl __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109 {
    #[inline]
    pub unsafe fn call_string_ref(
        this: *const Self,
        __key: *const basic_string<i8>,
        __args2: *mut pair_const_string_Value,
    ) -> pair<__tree_iterator_5292, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_adff::__find_equal_string___tree_const_iterator_6732(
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
            __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
        >(*child);
        let mut inserted = false;
        if (*child).is_null() {
            let mut h = __tree_adff::__construct_node_pair_string_Value((*this).this_, __args2);
            let _h = rt::guard(&raw mut h);
            __tree_adff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_a692::__Cr_get_const_01239(&raw const h)),
            );
            r = unique_ptr_a692::release(&raw mut h);
            inserted = true;
        }
        pair::<__tree_iterator_5292, bool>::__Cr_new_T_T_155_a811d(__tree_iterator_5292::new_T(r), inserted)
    }
}

impl __tree_AddressRegion_e6d1 {
    #[inline]
    pub unsafe fn __insert_range_unique_adf4(
        this: *mut Self,
        mut __first: *const AddressRegion,
        __last: *const AddressRegion,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<AddressRegion, AddressRegion>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_dc55::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_0119b(this, *__first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
        >(this))));
        while __first != __last {
            __try_key_extraction_AddressRegion_7330(
                __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __insert_range_unique_04d2(
        this: *mut Self,
        mut __first: __wrap_iter<*const PositionTableEntry>,
        __last: __wrap_iter<*const PositionTableEntry>,
    ) {
        if __Cr_op_eq_T_T_1f82b::<PositionTableEntry>(__first, __last) {
            return;
        }
        if Self::__root::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f2a4::release(
                    &mut rt::scoped(Self::__Cr___construct_node_T_2042_0119b(this, *__first.op_deref())).0,
                )),
            );
            __wrap_iter::<*const PositionTableEntry>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        let mut max_node = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
        >(__tree_max(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
            __tree_node_base_void_ptr,
        >(Self::__root::<
            __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
        >(this))));
        while !__Cr_op_eq_T_T_1f82b::<PositionTableEntry>(__first, __last) {
            __try_key_extraction_a97a(
                __tree_3934___insert_range_unique_04d2_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __tree_3934___insert_range_unique_04d2_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first.op_deref(),
            );
            __wrap_iter::<*const PositionTableEntry>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn find_PositionTableEntry(this: *mut Self, __key: *const PositionTableEntry) -> __tree_iterator_8062 {
        let mut parts = Self::__find_equal_PositionTableEntry(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>(this);
        }
        __tree_iterator_8062::new_T(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
        >(*match_))
    }

    pub unsafe fn __find_equal_PositionTableEntry(
        this: *mut Self,
        __v: *const PositionTableEntry,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::__Cr_value_comp_675a7(this);
        let comp = __Cr___lazy_synth_three_way_comparator_e8545::<PositionTableEntryComparer, PositionTableEntry>::new(
            transparent,
        );
        loop {
            let comp_res =
                __Cr___lazy_synth_three_way_comparator_e8545::<PositionTableEntryComparer, PositionTableEntry>::call(
                    &raw const comp,
                    __v,
                    __Cr___tree_node_c55ed::<PositionTableEntry, PositionTableEntry>::__get_value(nd),
                );
            if __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__Cr___less_const_5d344(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>((*nd).base.base.__left_);
            } else if __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__Cr___greater_const_a8790(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>((*nd).base.__right_);
            } else {
                return pair::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>::__Cr_new_T_T_155_a811d(__Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>, __tree_end_node___tree_node_base_void_ptr_ptr>(nd), node_ptr);
            }
        }
    }
}

impl __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186 {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref_const(this: *const Self, __key: *const i32, __val: *const i32) {
        if (*__tree_i32_less_i32_allocator_i32::__Cr_value_comp_675a7((*this).this_))
            .__Cr_call_T_T_const_07e87(*<__Cr___tree_node_51565<i32>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_i32_less_i32_allocator_i32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<i32>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<i32>, __tree_node_base_void_ptr>(
                    unique_ptr_8cd4::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_8cd4::release(&raw mut nd);
        } else {
            let mut parts =
                __tree_i32_less_i32_allocator_i32::__Cr___find_equal_i32_i32_ref_1944_48fc2((*this).this_, __key);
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
                    __tree_i32_less_i32_allocator_i32::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_i32_less_i32_allocator_i32::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_51565<i32>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_8cd4::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_b4ae___insert_range_unique_fe8b_Lambda_1186 {
    #[inline]
    pub unsafe fn call_i32_ref_pair_const_i32_i32_ref_const(
        this: *const Self,
        __key: *const i32,
        __val: *const pair<i32, i32>,
    ) {
        if (*__tree_b4ae::__Cr_value_comp_675a7((*this).this_)).call_pair_const_i32_i32_ref(
            *__tree_node___value_type_i32_i32_void_ptr::__get_value(*(*this).__max_node),
            *__key,
        ) {
            // __key > __max_node
            let mut nd = __tree_b4ae::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node___value_type_i32_i32_void_ptr,
                    __tree_node_base_void_ptr,
                >(unique_ptr_cba8::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_cba8::release(&raw mut nd);
        } else {
            let mut parts = __tree_b4ae::__Cr___find_equal_i32_ref_1944_6bd21((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_b4ae::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_b4ae::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node___value_type_i32_i32_void_ptr,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_cba8::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_5dee___insert_range_unique_3453_Lambda_1186 {
    #[inline]
    pub unsafe fn call_MachineRepresentation_ref(
        this: *const Self,
        __key: *const MachineRepresentation,
        __val: *const pair<u8, i32>,
    ) {
        if (*__tree_5dee::__Cr_value_comp_675a7((*this).this_))
            .call_pair_const_MachineRepresentation_i32_ref(*__tree_node_1bd3::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_5dee::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_5dee::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_1bd3,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_node_base_void_ptr>(
                    unique_ptr_d67b::__Cr_get_const_01239(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_d67b::release(&raw mut nd);
        } else {
            let mut parts = __tree_5dee::__find_equal_MachineRepresentation((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_5dee::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_5dee::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_1bd3, __tree_node_base_void_ptr>(
                        unique_ptr_d67b::release(&raw mut nd_2),
                    ),
                );
            }
        }
    }
}

impl __tree_b22f___insert_range_unique_8460_Lambda_1186 {
    #[inline]
    pub unsafe fn call_ShuffleKey_ref(
        this: *const Self,
        __key: *const ShuffleKey,
        __val: *const pair_const_ShuffleKey_6bb4,
    ) {
        if (*__tree_b22f::__Cr_value_comp_675a7((*this).this_)).call_pair_const_ShuffleKey_6bb4_ref(__Cr___tree_node_51565::<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>::__get_value(*(*this).__max_node), *__key) {
            // __key > __max_node
            let mut nd = __tree_b22f::__Cr___construct_node_T_2042_47f9f((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_b22f::__insert_node_at((*this).this_, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>, __tree_end_node___tree_node_base_void_ptr_ptr>(*(*this).__max_node), &raw mut (**(*this).__max_node).__right_, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>, __tree_node_base_void_ptr>(unique_ptr_0361::__Cr_get_const_01239(&raw const nd)));
            *(*this).__max_node = unique_ptr_0361::release(&raw mut nd);
        } else {
            let mut parts = __tree_b22f::__Cr___find_equal_T_1944_f13dd((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr>(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_b22f::__Cr___construct_node_T_2042_47f9f((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_b22f::__insert_node_at((*this).this_, *parent, child, __Cr___static_fancy_pointer_cast_T_245_164bf::<__Cr___tree_node_51565<__value_type_ShuffleKey_const_array_i8_16, pair_const_ShuffleKey_6bb4>, __tree_node_base_void_ptr>(unique_ptr_0361::release(&raw mut nd_2)));
            }
        }
    }
}

impl __tree_string_0721___insert_range_unique_402a_Lambda_1186 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_6f0d2(
        this: *const Self,
        __key: *const basic_string<i8>,
        __val: *const basic_string<i8>,
    ) {
        if (*__tree_string_0721::__Cr_value_comp_675a7((*this).this_))
            .call(__tree_node_string_void_ptr::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            let mut nd = __tree_string_0721::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __val);
            let _nd = rt::guard(&raw mut nd);
            __tree_string_0721::__insert_node_at(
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
            let mut parts = __tree_string_0721::__Cr___find_equal_string_string_ref_1944_5a46b((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_string_0721::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_0721::__insert_node_at(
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

impl __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186 {
    #[inline]
    pub unsafe fn call_usize_ref_usize_ref_const(this: *const Self, __key: *const usize, __val: *const usize) {
        if (*__tree_usize_less_usize_allocator_usize::__Cr_value_comp_675a7((*this).this_))
            .call_usize_ref(*__Cr___tree_node_c55ed::<usize, usize>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd =
                __tree_usize_less_usize_allocator_usize::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_usize_less_usize_allocator_usize::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<usize, usize>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<usize, usize>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_242f::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_242f::release(&raw mut nd);
        } else {
            let mut parts =
                __tree_usize_less_usize_allocator_usize::__Cr___find_equal_usize_ref_1944_45287((*this).this_, __key);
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
                    __tree_usize_less_usize_allocator_usize::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_usize_less_usize_allocator_usize::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<usize, usize>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_242f::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186 {
    #[inline]
    pub unsafe fn call_AddressRegion_ref(this: *const Self, __key: *const AddressRegion, __val: *const AddressRegion) {
        if (*__tree_AddressRegion_e6d1::__Cr_value_comp_675a7((*this).this_))
            .call(*__Cr___tree_node_c55ed::<AddressRegion, AddressRegion>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_AddressRegion_e6d1::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_AddressRegion_e6d1::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_dc55::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_dc55::release(&raw mut nd);
        } else {
            let mut parts = __tree_AddressRegion_e6d1::__find_equal_AddressRegion((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_AddressRegion_e6d1::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_AddressRegion_e6d1::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<AddressRegion, AddressRegion>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_dc55::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_3934___insert_range_unique_04d2_Lambda_1186 {
    #[inline]
    pub unsafe fn call_PositionTableEntry_ref(
        this: *const Self,
        __key: *const PositionTableEntry,
        __val: *const PositionTableEntry,
    ) {
        if (*__tree_3934::__Cr_value_comp_675a7((*this).this_)).call(
            *__Cr___tree_node_c55ed::<PositionTableEntry, PositionTableEntry>::__get_value(*(*this).__max_node),
            *__key,
        ) {
            // __key > __max_node
            let mut nd = __tree_3934::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_3934::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f2a4::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_f2a4::release(&raw mut nd);
        } else {
            let mut parts = __tree_3934::__find_equal_PositionTableEntry((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_3934::__Cr___construct_node_T_2042_0119b((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_3934::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_f2a4::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186 {
    #[inline]
    pub unsafe fn call_OpIndex_ref(this: *const Self, __key: *const OpIndex, __val: *const OpIndex) {
        if (*__tree_OpIndex_6ba4::__Cr_value_comp_675a7((*this).this_))
            .call_OpIndex_ref(*<__Cr___tree_node_51565<OpIndex>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            let mut nd = __tree_OpIndex_6ba4::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
            let _nd = rt::guard(&raw mut nd);
            __tree_OpIndex_6ba4::__insert_node_at(
                (*this).this_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<OpIndex>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_51565<OpIndex>,
                    __tree_node_base_void_ptr,
                >(unique_ptr_f80f::__Cr_get_const_01239(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_f80f::release(&raw mut nd);
        } else {
            let mut parts = __tree_OpIndex_6ba4::__Cr___find_equal_OpIndex_OpIndex_ref_1944_e6cac((*this).this_, __key);
            let parent = __Cr_get_T_610_8d36b::<
                *mut __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            let child = __Cr_get_T_610_df36d::<
                __tree_end_node___tree_node_base_void_ptr_ptr,
                *mut __tree_node_base_void_ptr,
            >(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_OpIndex_6ba4::__Cr___construct_node_T_2042_24ff5((*this).this_, *__val);
                let _nd_2 = rt::guard(&raw mut nd_2);
                __tree_OpIndex_6ba4::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_51565<OpIndex>,
                        __tree_node_base_void_ptr,
                    >(unique_ptr_f80f::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_b5e7 {
    #[inline]
    pub unsafe fn find_const_AstRawString_ptr(
        this: *const Self,
        __key: *const *const AstRawString,
    ) -> __tree_const_iterator_ff28 {
        let mut parts = Self::__find_equal_AstRawString_ptr_ref_const_1437(this, __key);
        let match_ = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_ff28::__Cr_new_T_d150f(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_a337,
        >(*match_))
    }

    pub unsafe fn __count_multi_const_AstRawString_ptr(this: *const Self, __k: *const *const AstRawString) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<__tree_node_a337>(this);
        let comp = __lazy_synth_three_way_comparator_79e4::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_79e4::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __k,
                __tree_node_a337::__get_value(rt_),
            );
            if __lazy_compare_result::<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>::__Cr___less_const_994d7(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.base.__left_);
            } else if __lazy_compare_result::<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>::__Cr___greater_const_3468e(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.__right_);
            } else {
                return __Cr_distance_T_T_73_ddf07::<__value_type<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>, __tree_node_a337>(Self::__lower_bound_multi_const_AstRawString_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.base.__left_), __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_)), Self::__upper_bound_multi_const_AstRawString_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.__right_), result)) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi_const_AstRawString_ptr(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut __tree_node_a337,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_ff28 {
        while !__root.is_null() {
            if !__map_value_compare_c6e9::call_pair_const_AstRawString_ptr_Entry_ptr_ref_AstRa(
                Self::value_comp_const(this),
                *__tree_node_a337::__get_value(__root),
                *__v,
            ) {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_a337,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                    (*__root).base.base.__left_,
                );
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                    (*__root).base.__right_,
                );
            }
        }
        __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __upper_bound_multi_const_AstRawString_ptr(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut __tree_node_a337,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_ff28 {
        while !__root.is_null() {
            if __map_value_compare_c6e9::call_AstRawString_ptr_ref(
                Self::value_comp_const(this),
                *__v,
                *__tree_node_a337::__get_value(__root),
            ) {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_a337,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                    (*__root).base.base.__left_,
                );
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>(
                    (*__root).base.__right_,
                );
            }
        }
        __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __equal_range_multi_const_AstRawString_ptr(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> pair<__tree_const_iterator_ff28, __tree_const_iterator_ff28> {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<__tree_node_a337>(this);
        let comp = __lazy_synth_three_way_comparator_79e4::__Cr_new_T_c446b(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_79e4::__Cr_call_T_T_const_8a143(
                &raw const comp,
                __k,
                __tree_node_a337::__get_value(rt_),
            );
            if __lazy_compare_result::<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>::__Cr___less_const_994d7(&raw const comp_res) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.base.__left_);
            } else if __lazy_compare_result::<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>::__Cr___greater_const_3468e(&raw const comp_res) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.__right_);
            } else {
                return pair::<__tree_const_iterator_ff28, __tree_const_iterator_ff28>::__Cr_new_T_T_155_a811d(Self::__lower_bound_multi_const_AstRawString_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.base.__left_), __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_a337, __tree_end_node___tree_node_base_void_ptr_ptr>(rt_)), Self::__upper_bound_multi_const_AstRawString_ptr(this, __k, __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_a337>((*rt_).base.__right_), result));
            }
        }
        pair::<__tree_const_iterator_ff28, __tree_const_iterator_ff28>::__Cr_new_T_T_155_a811d(
            __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
            __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
        )
    }
}

impl __tree_6a1b {
    #[inline]
    pub unsafe fn __find_equal_const_AstRawString_ptr_const(
        this: *const Self,
        __v: *const *const AstRawString,
    ) -> pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> {
        Self::__Cr___find_equal_const_AstRawString_ptr_AstRawString_ptr_ref_1944_a5e5e(this as *mut Self, __v)
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __assign_value_string_string_ref_string_0(
        __lhs: *mut basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(__lhs, __rhs);
    }

    #[inline]
    pub unsafe fn __construct_from_tree_Lambda___tree_node_string_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __tree_node_string_void_ptr,
        __construct: __tree_string_f36e___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_string_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_string_void_ptr>();
        }
        let mut new_node = __tree_string_f36e___copy_construct_tree_Lambda::call_string_ref(
            &raw const __construct,
            __tree_node_string_void_ptr::__get_value(__src),
        );
        let _new_node = rt::guard(&raw mut new_node);
        let mut left =
            <__Cr_unique_ptr_b539b<__tree_node_string_void_ptr, __tree_string_f36e___tree_deleter>>::new_T_T_176(
                Self::__construct_from_tree_Lambda___tree_node_string_void_ptr_ptr(
                    this,
                    __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __tree_node_string_void_ptr,
                    >((*__src).base.base.__left_),
                    __construct,
                ),
                __tree_string_f36e___tree_deleter::new(this as *mut allocator<__tree_node_string_void_ptr>),
            );
        let _left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda___tree_node_string_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_string_void_ptr>(
                (*__src).base.__right_,
            ),
            __construct,
        );
        let new_node_ptr = unique_ptr_23fa::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ =
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                <__Cr_unique_ptr_b539b<__tree_node_string_void_ptr, __tree_string_f36e___tree_deleter>>::release(
                    &raw mut left,
                ),
            );
        (*new_node_ptr).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_string_void_ptr,
            __tree_node_base_void_ptr,
        >(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree___tree_node_string_void_ptr_ptr(
        this: *mut Self,
        __src: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        Self::__construct_from_tree_Lambda___tree_node_string_void_ptr_ptr(
            this,
            __src,
            __tree_string_f36e___copy_construct_tree_Lambda { this_: this, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda___tree_node_string_void_ptr_ptr(
        this: *mut Self,
        __dest: *mut __tree_node_string_void_ptr,
        __src: *mut __tree_node_string_void_ptr,
        __assign: __tree_string_f36e___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_string_f36e___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node_string_void_ptr {
        if __src.is_null() {
            Self::__Cr_destroy___tree_node_string_void_ptr_ptr_6c173(this, __dest);
            return std::ptr::null_mut::<__tree_node_string_void_ptr>();
        }
        __tree_string_f36e___copy_assign_tree_Lambda_1656::call_string_ref(
            &raw const __assign,
            __tree_node_string_void_ptr::__get_value(__dest),
            __tree_node_string_void_ptr::__get_value(__src),
        );
        (*__dest).base.__is_black_ = (*__src).base.__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.base.__left_.is_null() {
            (*__dest).base.base.__left_ =
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    Self::__assign_from_tree_Lambda_Lambda___tree_node_string_void_ptr_ptr(
                        this,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __tree_node_string_void_ptr,
                        >((*__dest).base.base.__left_),
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __tree_node_string_void_ptr,
                        >((*__src).base.base.__left_),
                        __assign,
                        __construct_subtree,
                    ),
                );
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*__src).base.base.__left_.is_null() {
            let new_left = __tree_string_f36e___copy_assign_tree_Lambda_1657::call___tree_node_string_void_ptr_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_string_void_ptr>(
                    (*__src).base.base.__left_,
                ),
            );
            (*__dest).base.base.__left_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_node_base_void_ptr,
            >(new_left);
            (*new_left).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).base.__right_.is_null() {
            (*__dest).base.__right_ =
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_string_void_ptr, __tree_node_base_void_ptr>(
                    Self::__assign_from_tree_Lambda_Lambda___tree_node_string_void_ptr_ptr(
                        this,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __tree_node_string_void_ptr,
                        >((*__dest).base.__right_),
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __tree_node_string_void_ptr,
                        >((*__src).base.__right_),
                        __assign,
                        __construct_subtree,
                    ),
                );
        } else if !(*__src).base.__right_.is_null() {
            let new_right = __tree_string_f36e___copy_assign_tree_Lambda_1657::call___tree_node_string_void_ptr_ptr(
                &raw const __construct_subtree,
                __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __tree_node_string_void_ptr>(
                    (*__src).base.__right_,
                ),
            );
            (*__dest).base.__right_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_node_base_void_ptr,
            >(new_right);
            (*new_right).base.__parent_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_end_node___tree_node_base_void_ptr_ptr,
            >(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree___tree_node_string_void_ptr_ptr(
        this: *mut Self,
        __dest: *mut __tree_node_string_void_ptr,
        __src: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda___tree_node_string_void_ptr_ptr(
            this,
            __dest,
            __src,
            __tree_string_f36e___copy_assign_tree_Lambda_1656 { _empty: 0, _of: std::marker::PhantomData },
            __tree_string_f36e___copy_assign_tree_Lambda_1657 { this_: this, _of: std::marker::PhantomData },
        )
    }

    pub unsafe fn __Cr_op_assign___tree_string_f36e_ref_91927(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __Cr_less_755af::<basic_string<i8>>::__Cr_op_assign_T_b9525(
            Self::__Cr_value_comp_675a7(this),
            *Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_node_base_void_ptr,
            >(Self::__copy_assign_tree___tree_node_string_void_ptr_ptr(
                this,
                Self::__root::<__tree_node_string_void_ptr>(this),
                Self::__root::<__tree_node_string_void_ptr>(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_string_void_ptr,
                __tree_node_base_void_ptr,
            >(Self::__copy_construct_tree___tree_node_string_void_ptr_ptr(
                this,
                Self::__root::<__tree_node_string_void_ptr>(__t),
            ));
            if !Self::__root::<__tree_node_string_void_ptr>(this).is_null() {
                (*Self::__root::<__tree_node_string_void_ptr>(this)).base.__parent_ = Self::__end_node(this);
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
}

impl __tree_i32_less_i32_b11c___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_i32_void_ptr_ptr(this: *mut Self, __ptr: *mut __Cr___tree_node_51565<i32>) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_i32_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<i32>>(
                (*__ptr).base.__left_,
            ),
        );
        let right = (*__ptr).__right_;
        allocator_traits_b004::__Cr_deallocate_T_T_usize_8f731((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_i32_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_51565<i32>>(
                right,
            ),
        );
    }
}

impl __tree_adff___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_40e4_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_40e4_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_856a>::__Cr_destroy_T_T_372_fb3e1(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_Value, pair_const_string_Value>::__get_value(__ptr),
        );
        allocator_traits::<allocator_856a>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_40e4_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Value, pair_const_string_Value>,
            >(right),
        );
    }
}

impl __tree_a712___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_f348_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_f348_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_c820>::destroy_3372(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_c820>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_f348_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_vector_i32, pair_const_string_9b1d>,
            >(right),
        );
    }
}

impl __tree_f332___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_e372_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_e372_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_176d>::destroy_f2ab(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_176d>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_e372_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_unique_ptr_GcHistogram, pair_const_string_5cdf>,
            >(right),
        );
    }
}

impl __tree_0e98___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_8d84_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_8d84_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_5891>::destroy_c37b(
            *(*this).__alloc_,
            __Cr___tree_node_c55ed::<__value_type_string_Global_Module, pair_const_string_Global_Module>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<allocator_5891>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_8d84_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
            >(right),
        );
    }
}

impl __tree_e42e___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_977d_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_977d_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<allocator_f882>::destroy_e879(*(*this).__alloc_, __Cr___tree_node_c55ed::<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>::__get_value(__ptr));
        allocator_traits::<allocator_f882>::__Cr_deallocate_T_T_usize_3a201((*this).__alloc_, __ptr, 1);
        Self::call___tree_node_977d_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_CapturedOperation, pair_const_string_CapturedOperation>,
            >(right),
        );
    }
}

impl __tree_usize_less_usize_b382___tree_deleter {
    #[inline]
    pub unsafe fn call___tree_node_usize_void_ptr_ptr(
        this: *mut Self,
        __ptr: *mut __Cr___tree_node_c55ed<usize, usize>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call___tree_node_usize_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<usize, usize>,
            >((*__ptr).base.base.__left_),
        );
        let right = (*__ptr).base.__right_;
        allocator_traits::<StrongRootAllocator___tree_node_usize_void_ptr>::__Cr_deallocate_T_T_usize_64ce3(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call___tree_node_usize_void_ptr_ptr(
            this,
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<usize, usize>,
            >(right),
        );
    }
}

impl __tree_2a69___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_pair_const_Key_Key_ref(
        this: *const Self,
        __val: *const pair<InterpreterState_Key, InterpreterState_Key>,
    ) -> unique_ptr_d00f {
        __tree_2a69::__Cr___construct_node_T_2042_47f9f((*this).this_, __val)
    }
}

impl __tree_string_f36e___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *const basic_string<i8>) -> unique_ptr_23fa {
        __tree_string_f36e::__Cr___construct_node_string_ref_2042_a72ef((*this).this_, __val)
    }
}

impl __tree_string_f36e___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __lhs: *mut basic_string<i8>, __rhs: *const basic_string<i8>) {
        __tree_string_f36e::__assign_value_string_string_ref_string_0(__lhs, __rhs);
    }
}

impl __tree_string_f36e___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call___tree_node_string_void_ptr_ptr(
        this: *const Self,
        __nd: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        __tree_string_f36e::__copy_construct_tree___tree_node_string_void_ptr_ptr((*this).this_, __nd)
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const *mut Node,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::__Cr_value_comp_675a7(this))
                    .__Cr_call_T_T_const_2b0dd(*__v, *__Cr___tree_node_c55ed::<*mut Node, *mut Node>::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                        >((*nd).base.base.__left_);
                    } else {
                        *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __tree_node_base_void_ptr,
                        __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                    >((*nd).base.__right_);
                } else {
                    *__parent = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                        __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                        __tree_end_node___tree_node_base_void_ptr_ptr,
                    >(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }

    pub unsafe fn __count_multi_Node_ptr(this: *const Self, __k: *const *mut Node) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(this);
        let comp = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d::new(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d::call(
                &raw const comp,
                __k,
                __Cr___tree_node_c55ed::<*mut Node, *mut Node>::__get_value(rt_),
            );
            if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47::__Cr___less_const_0d09f(
                &raw const comp_res,
            ) {
                result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(rt_);
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*rt_).base.base.__left_);
            } else if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47::__Cr___greater_const_05def(
                &raw const comp_res,
            ) {
                rt_ = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*rt_).base.__right_);
            } else {
                return __Cr_distance_T_T_73_ddf07::<*mut Node, __Cr___tree_node_c55ed<*mut Node, *mut Node>>(
                    Self::__lower_bound_multi_Node_ptr(
                        this,
                        __k,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                        >((*rt_).base.base.__left_),
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                            __tree_end_node___tree_node_base_void_ptr_ptr,
                        >(rt_),
                    ),
                    Self::__upper_bound_multi_Node_ptr(
                        this,
                        __k,
                        __Cr___static_fancy_pointer_cast_T_245_164bf::<
                            __tree_node_base_void_ptr,
                            __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                        >((*rt_).base.__right_),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }

    pub unsafe fn __lower_bound_multi_Node_ptr(
        this: *const Self,
        __v: *const *mut Node,
        mut __root: *mut __Cr___tree_node_c55ed<*mut Node, *mut Node>,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        while !__root.is_null() {
            if !(*Self::value_comp_const(this))
                .__Cr_call_T_T_const_2b0dd(*__Cr___tree_node_c55ed::<*mut Node, *mut Node>::__get_value(__root), *__v)
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*__root).base.base.__left_);
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*__root).base.__right_);
            }
        }
        __tree_const_iterator_Node_ptr_cf3d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }

    pub unsafe fn __upper_bound_multi_Node_ptr(
        this: *const Self,
        __v: *const *mut Node,
        mut __root: *mut __Cr___tree_node_c55ed<*mut Node, *mut Node>,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        while !__root.is_null() {
            if (*Self::value_comp_const(this))
                .__Cr_call_T_T_const_2b0dd(*__v, *__Cr___tree_node_c55ed::<*mut Node, *mut Node>::__get_value(__root))
            {
                __result = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                    __tree_end_node___tree_node_base_void_ptr_ptr,
                >(__root);
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*__root).base.base.__left_);
            } else {
                __root = __Cr___static_fancy_pointer_cast_T_245_164bf::<
                    __tree_node_base_void_ptr,
                    __Cr___tree_node_c55ed<*mut Node, *mut Node>,
                >((*__root).base.__right_);
            }
        }
        __tree_const_iterator_Node_ptr_cf3d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }
}
