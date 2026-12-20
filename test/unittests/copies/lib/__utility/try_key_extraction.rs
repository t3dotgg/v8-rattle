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
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__hash_table::{
    __hash_iterator_0631, __hash_iterator_17f6, __hash_iterator_677f, __hash_iterator_8302,
    __hash_iterator___hash_node_OpIndex_void_ptr_ptr, __hash_iterator___hash_node_u32_void_ptr_ptr,
    __hash_iterator_c526, __hash_iterator_d41a, __hash_iterator_fa54,
    __hash_table_02c7___emplace_unique_1f7a_Lambda_792, __hash_table_02c7___emplace_unique_1f7a_Lambda_841,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841, __hash_table_44bf___emplace_unique_b656_Lambda_792,
    __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda, __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841,
    __hash_table_b095___emplace_unique_ee6b_Lambda_792, __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __hash_table_efee___emplace_unique_c759_Lambda_792, __hash_table_efee___emplace_unique_c759_Lambda_841,
};
use crate::lib::__tree::{
    __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45,
    __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090_396be,
    __tree_0a7e___emplace_unique_a656_Lambda_1078, __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090, __tree_2a69___emplace_unique_a716_Lambda_1078,
    __tree_2a69___emplace_unique_a716_Lambda_1090, __tree_36c3___emplace_unique_e714_Lambda_1078,
    __tree_36c3___emplace_unique_e714_Lambda_1090,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __tree_3934___insert_range_unique_04d2_Lambda_1186, __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __tree_461a___emplace_unique_49ca_Lambda_1078, __tree_461a___emplace_unique_49ca_Lambda_1090,
    __tree_5310___emplace_unique_e345_Lambda_1078, __tree_5310___emplace_unique_e345_Lambda_1090,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __tree_5dee___insert_range_unique_3453_Lambda_1186, __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090,
    __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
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
    __tree_b927___emplace_unique_d65e_Lambda_1090, __tree_cd45___emplace_unique_09e0_Lambda_1078,
    __tree_cd45___emplace_unique_09e0_Lambda_1090, __tree_cd45___emplace_unique_7b15_Lambda_1078,
    __tree_cd45___emplace_unique_7b15_Lambda_1090, __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    __tree_dc5d___emplace_unique_fca6_Lambda_1090, __tree_dd3b___emplace_unique_2381_Lambda_1078,
    __tree_dd3b___emplace_unique_2381_Lambda_1090, __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090, __tree_e42e___emplace_unique_7945_Lambda_1078,
    __tree_e42e___emplace_unique_7945_Lambda_1090, __tree_e42e___emplace_unique_b86e_Lambda_1078,
    __tree_e42e___emplace_unique_b86e_Lambda_1090, __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090, __tree_eda1___emplace_unique_963e_Lambda_1078,
    __tree_eda1___emplace_unique_963e_Lambda_1090,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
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
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090, __tree_iterator_03f3,
    __tree_iterator_0c80, __tree_iterator_1821, __tree_iterator_33c5, __tree_iterator_42c5, __tree_iterator_5292,
    __tree_iterator_5447, __tree_iterator_5d76, __tree_iterator_730f, __tree_iterator_7924, __tree_iterator_9011,
    __tree_iterator_988f, __tree_iterator_9bf2, __tree_iterator_OpIndex_7dd7, __tree_iterator_RuneRange_33a8,
    __tree_iterator_Tagged_Smi_4960, __tree_iterator_a877, __tree_iterator_ae44, __tree_iterator_b2cb,
    __tree_iterator_e4d2, __tree_iterator_e863, __tree_iterator_f32_0d29, __tree_iterator_f4c3,
    __tree_iterator_f64_cf1f, __tree_iterator_i16_fd76, __tree_iterator_i32_4dcd, __tree_iterator_i64_2685,
    __tree_iterator_i8_f7c6, __tree_iterator_isize_eb40, __tree_iterator_string_d3f1, __tree_iterator_u16_be7a,
    __tree_iterator_u32_7c70, __tree_iterator_u64_778a, __tree_iterator_u8_07f8, __tree_iterator_usize_c8e3,
    __tree_string_0721___emplace_unique_string_Lambda_1078, __tree_string_0721___emplace_unique_string_Lambda_1090,
    __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    __tree_string_0721___insert_range_unique_402a_Lambda_1202,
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
};
use crate::lib::__utility::pair::{
    pair, pair_2a48, pair_2ed6, pair_545e, pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32,
    pair_const_string_CapturedOperation, pair_const_string_Value, pair_const_string_i32,
    pair_const_usize_MoveOnlyType_usize, pair_const_usize_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::priority_tag::__priority_tag_0;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::address_region::AddressRegion;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{Constant, InstructionOperand};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::Script_Type;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::re2::src::re2::regexp::RuneRange;

pub unsafe fn __try_key_extraction_impl_string_deec(
    p1: __priority_tag_0,
    p2: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_792,
    __without_key: __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841,
    __args: *mut pair<*mut i8, bool>,
) -> pair<__hash_iterator_8302, bool> {
    __hash_table_29a1___emplace_unique_pair_i8_ptr_bool_Lambda_841::call_pair_i8_ptr_bool_ref(
        &raw const __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_impl_string_fe9d(
    p1: __priority_tag_0,
    p2: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __without_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __args: *mut *const i8,
    __args_5: *mut *mut rt::c_void,
) -> pair<__hash_iterator_17f6, bool> {
    __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841::call_i8_ptr_ref(
        &raw const __without_key,
        __args,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_impl_f64_fb6a(
    p1: __priority_tag_1,
    __with_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    p3: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090,
    __arg: *const f64,
) -> pair<__tree_iterator_f64_cf1f, bool> {
    __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078::call_f64_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_f32_424d(
    p1: __priority_tag_1,
    __with_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    p3: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
    __arg: *const f32,
) -> pair<__tree_iterator_f32_0d29, bool> {
    __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078::call_f32_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_5710(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    p3: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090,
    __arg: *const i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
    __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078::__Cr_call_i32_ref_i32_ref_const_a020b(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_5bd7(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    p3: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __arg: *mut i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
    __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078::__Cr_call_i32_ref_i32_ref_const_3de6c(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_5c50(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    p3: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __arg: *mut i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
    __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_void_Lambda_Lambda_i32_ref_0(
    p1: __priority_tag_1,
    __with_key: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186,
    p3: __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202,
    __arg: *const i32,
) {
    __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186::call_i32_ref_i32_ref_const(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_i64_3baf(
    p1: __priority_tag_1,
    __with_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    p3: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090,
    __arg: *const i64,
) -> pair<__tree_iterator_i64_2685, bool> {
    __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078::call_i64_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_isize_33dc(
    p1: __priority_tag_1,
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    p3: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090,
    __arg: *const isize,
) -> pair<__tree_iterator_isize_eb40, bool> {
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078::__Cr_call_isize_ref_isize_ref_const_f5847(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_isize_d535(
    p1: __priority_tag_1,
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    p3: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __arg: *mut isize,
) -> pair<__tree_iterator_isize_eb40, bool> {
    __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078::__Cr_call_isize_ref_isize_ref_const_36354(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_RuneRange_0b5d(
    p1: __priority_tag_1,
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    p3: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __arg: *const RuneRange,
) -> pair<__tree_iterator_RuneRange_33a8, bool> {
    __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078::__Cr_call_RuneRange_ref_RuneRange_ref_const_f3d37(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_RuneRange_bad6(
    p1: __priority_tag_1,
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    p3: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __arg: *mut RuneRange,
) -> pair<__tree_iterator_RuneRange_33a8, bool> {
    __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078::__Cr_call_RuneRange_ref_RuneRange_ref_const_e3cef(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i16_c4bd(
    p1: __priority_tag_1,
    __with_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    p3: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090,
    __arg: *const i16,
) -> pair<__tree_iterator_i16_fd76, bool> {
    __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078::call_i16_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i8_c465(
    p1: __priority_tag_1,
    __with_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    p3: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090,
    __arg: *const i8,
) -> pair<__tree_iterator_i8_f7c6, bool> {
    __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078::call_i8_ref(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_3501(
    p1: __priority_tag_1,
    __with_key: __tree_string_0721___emplace_unique_string_Lambda_1078,
    p3: __tree_string_0721___emplace_unique_string_Lambda_1090,
    __arg: *mut basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __tree_string_0721___emplace_unique_string_Lambda_1078::__Cr_call_string_ref_string_ref_const_4ec7d(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_void_b589(
    p1: __priority_tag_1,
    __with_key: __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    p3: __tree_string_0721___insert_range_unique_402a_Lambda_1202,
    __arg: *const basic_string<i8>,
) {
    __tree_string_0721___insert_range_unique_402a_Lambda_1186::__Cr_call_string_ref_string_ref_const_6f0d2(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_u8_9ab6(
    p1: __priority_tag_1,
    __with_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    p3: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090,
    __arg: *const u8,
) -> pair<__tree_iterator_u8_07f8, bool> {
    __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078::call_u8_ref(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_e010(
    p1: __priority_tag_1,
    __with_key: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078,
    p3: __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090,
    __arg: *mut u32,
) -> pair<__tree_iterator_u32_7c70, bool> {
    __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078::__Cr_call_u32_ref_u32_ref_const_a18ba(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_u64_3917(
    p1: __priority_tag_1,
    __with_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    p3: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090,
    __arg: *const u64,
) -> pair<__tree_iterator_u64_778a, bool> {
    __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078::call_u64_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_34d0(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    p3: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __arg: *mut usize,
) -> pair<__tree_iterator_usize_c8e3, bool> {
    __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078::__Cr_call_usize_ref_usize_ref_const_85f6e(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_57cb(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    p3: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090,
    __arg: *mut usize,
) -> pair<__tree_iterator_usize_c8e3, bool> {
    __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078::__Cr_call_usize_ref_usize_ref_const_5cce2(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_void_93d6(
    p1: __priority_tag_1,
    __with_key: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186,
    p3: __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202,
    __arg: *const usize,
) {
    __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186::call_usize_ref_usize_ref_const(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_u16_a5ba(
    p1: __priority_tag_1,
    __with_key: __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45,
    p3: __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090_396be,
    __arg: *const u16,
) -> pair<__tree_iterator_u16_be7a, bool> {
    __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45::__Cr_call_u16_ref_u16_ref_const_9c153(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_AddressRegion_026a(
    p1: __priority_tag_1,
    __with_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    p3: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __arg: *const AddressRegion,
) {
    __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186::call_AddressRegion_ref(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_e385(
    p1: __priority_tag_1,
    __with_key: __tree_3934___insert_range_unique_04d2_Lambda_1186,
    p3: __tree_3934___insert_range_unique_04d2_Lambda_1202,
    __arg: *const PositionTableEntry,
) {
    __tree_3934___insert_range_unique_04d2_Lambda_1186::call_PositionTableEntry_ref(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_Tagged_Smi_6d67(
    p1: __priority_tag_1,
    __with_key: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078,
    p3: __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090,
    __arg: *mut Tagged_Smi,
) -> pair<__tree_iterator_Tagged_Smi_4960, bool> {
    __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078::call_Tagged_Smi_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_4946(
    p1: __priority_tag_1,
    __with_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    p3: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __arg: *const InstructionOperand,
) -> pair<__tree_iterator_9011, bool> {
    __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078::__Cr_call_InstructionOperand_ref_InstructionOperand_ref_c_05e6d(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_OpIndex_7360(
    p1: __priority_tag_1,
    __with_key: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792,
    p3: __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_841,
    __arg: *const OpIndex,
) -> pair<__hash_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
    __hash_table_OpIndex_a08c___emplace_unique_OpIndex_ref_Lambda_792::__Cr_call_OpIndex_ref_OpIndex_ref_const_84641(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_OpIndex_08ec(
    p1: __priority_tag_1,
    __with_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    p3: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __arg: *const OpIndex,
) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
    __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078::__Cr_call_OpIndex_ref_OpIndex_ref_const_377df(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_OpIndex_void_0afe(
    p1: __priority_tag_1,
    __with_key: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186,
    p3: __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202,
    __arg: *const OpIndex,
) {
    __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186::call_OpIndex_ref(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_NodeType_df3b(
    p1: __priority_tag_1,
    __with_key: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    p3: __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841,
    __arg: *const NodeType,
) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792::call_NodeType_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_03e6(
    p1: __priority_tag_1,
    __with_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    p3: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __arg: *const CanonicalTypeIndex,
) -> pair<__hash_iterator_c526, bool> {
    __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792::call_CanonicalTypeIndex_ref(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_c236(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __arg: *const pair<i32, i32>,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda::__Cr_call_i32_ref_pair_const_i32_i32_ref_const_83ca7(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_d261(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __arg: *const pair<i32, i32>,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda::__Cr_call_i32_ref_pair_i32_i32_ref_const_a793f(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_0e79(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __arg: *mut pair<i32, i32>,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda::__Cr_call_i32_ref_pair_const_i32_i32_ref_const_703f7(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6383(
    p1: __priority_tag_1,
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda,
    p3: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __arg: *mut pair<i32, i32>,
) -> pair_2ed6 {
    __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda::__Cr_call_i32_ref_pair_i32_i32_ref_const_3fc4e(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_c6f5(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090,
    __arg: *mut pair<i32, i32>,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078::__Cr_call_i32_ref_pair_const_i32_i32_ref_const_95438(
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
) -> pair<__tree_iterator_5447, bool> {
    __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078::call_i32_ref_pair_const_i32_MoveOnlyType_i32_ref_con(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_1e5d(
    p1: __priority_tag_1,
    __with_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    p3: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090,
    __arg: *mut pair<i32, Constant>,
) -> pair<__tree_iterator_e4d2, bool> {
    __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078::call_i32_ref_pair_i32_Constant_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_void_Lambda_a00e(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___insert_range_unique_fe8b_Lambda_1186,
    p3: __tree_b4ae___insert_range_unique_fe8b_Lambda_1202,
    __arg: *const pair<i32, i32>,
) {
    __tree_b4ae___insert_range_unique_fe8b_Lambda_1186::call_i32_ref_pair_const_i32_i32_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_string_565c(
    p1: __priority_tag_1,
    __with_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    p3: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __arg: *mut pair_const_string_i32,
) -> pair<__hash_iterator_d41a, bool> {
    __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792::call_string_ref_pair_const_string_i32_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_65be(
    p1: __priority_tag_1,
    __with_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    p3: __tree_adff___emplace_unique_pair_string_Value_Lambda_1090,
    __arg: *mut pair_const_string_Value,
) -> pair<__tree_iterator_5292, bool> {
    __tree_adff___emplace_unique_pair_string_Value_Lambda_1078::call_string_ref_pair_string_Value_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_033d(
    p1: __priority_tag_1,
    __with_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    p3: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __arg: *mut pair_const_string_Value,
) -> pair<__tree_iterator_5292, bool> {
    __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109::call_string_ref(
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
) -> pair<__tree_iterator_988f, bool> {
    __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078::call_string_ref_pair_const_string_i32_ref_const(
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
) -> pair<__tree_iterator_03f3, bool> {
    __tree_e42e___emplace_unique_b86e_Lambda_1078::call_string_ref_pair_const_string_CapturedOperation_(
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
) -> pair<__hash_iterator_677f, bool> {
    __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792::call_usize_ref_pair_const_usize_string_ref_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_d464(
    p1: __priority_tag_1,
    __with_key: __tree_36c3___emplace_unique_e714_Lambda_1078,
    p3: __tree_36c3___emplace_unique_e714_Lambda_1090,
    __arg: *mut pair_const_usize_MoveOnlyType_usize,
) -> pair<__tree_iterator_ae44, bool> {
    __tree_36c3___emplace_unique_e714_Lambda_1078::call_usize_ref_pair_const_usize_MoveOnlyType_usize_r(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_dfdc(
    p1: __priority_tag_1,
    __with_key: __tree_5dee___insert_range_unique_3453_Lambda_1186,
    p3: __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __arg: *const pair<u8, i32>,
) {
    __tree_5dee___insert_range_unique_3453_Lambda_1186::call_MachineRepresentation_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_592d(
    p1: __priority_tag_1,
    __with_key: __tree_eda1___emplace_unique_963e_Lambda_1078,
    p3: __tree_eda1___emplace_unique_963e_Lambda_1090,
    __arg: *mut pair<InstructionOperand, u8>,
) -> pair<__tree_iterator_b2cb, bool> {
    __tree_eda1___emplace_unique_963e_Lambda_1078::call_InstructionOperand_ref_pair_998d_ref_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_ShuffleKey_void_f6b1(
    p1: __priority_tag_1,
    __with_key: __tree_b22f___insert_range_unique_8460_Lambda_1186,
    p3: __tree_b22f___insert_range_unique_8460_Lambda_1202,
    __arg: *const pair_const_ShuffleKey_6bb4,
) {
    __tree_b22f___insert_range_unique_8460_Lambda_1186::call_ShuffleKey_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_i32_57ae(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __arg1: *const i32,
    __arg2: *const i32,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078::__Cr_call_i32_ref_i32_ref_i32_ref_const_0ec9f(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_56c2(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090,
    __arg1: *mut i32,
    __arg2: *mut i32,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078::__Cr_call_i32_ref_i32_ref_i32_ref_const_8ff4c(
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
    __arg1: *mut basic_string<i8>,
    __arg2: *mut usize,
) -> pair<__hash_iterator_0631, bool> {
    __hash_table_9907___emplace_unique_string_usize_Lambda_792::call_string_ref_string_ref_usize_ref_const(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_4e4a(
    p1: __priority_tag_1,
    __with_key: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078,
    p3: __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090,
    __arg1: *const basic_string<i8>,
    __arg2: *mut ModuleGraphTest_ExportSnapshot,
) -> pair<__tree_iterator_7924, bool> {
    __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078::call_string_ref_string_ref_ExportSnapshot_ref_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_8da9(
    p1: __priority_tag_1,
    __with_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    p3: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090,
    __arg1: *mut basic_string<i8>,
    __arg2: *mut Global<Module>,
) -> pair<__tree_iterator_9bf2, bool> {
    __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078::call_string_ref_string_ref_Global_Module_ref_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_usize_8aa9(
    p1: __priority_tag_1,
    __with_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    p3: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __arg1: *mut usize,
    __arg2: *mut MoveOnlyType<usize>,
) -> pair<__tree_iterator_ae44, bool> {
    __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078::call_usize_ref_usize_ref_MoveOnlyType_usize_ref_cons(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_8f35(
    p1: __priority_tag_1,
    __with_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    p3: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __arg1: *mut MachineRepresentation,
    __arg2: *const i32,
) -> pair<__tree_iterator_a877, bool> {
    __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078::__Cr_call_MachineRepresentation_ref_MachineRepresentation_64eed(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_7238(
    p1: __priority_tag_1,
    __with_key: __hash_table_efee___emplace_unique_c759_Lambda_792,
    p3: __hash_table_efee___emplace_unique_c759_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_545e {
    __hash_table_efee___emplace_unique_c759_Lambda_792::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_e8907(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_73bf(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_1a62_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_1a62_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_1a62_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_90879(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_0854(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_8a04_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_8a04_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: *mut __Cr_tuple_39ed7<*mut i32>,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_8a04_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_4c552(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6c83(
    p1: __priority_tag_1,
    __with_key: __tree_b4ae___emplace_unique_1cb6_Lambda_1078,
    p3: __tree_b4ae___emplace_unique_1cb6_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut i32>,
    __tuple2: *mut __Cr_tuple_39ed7<*const i32>,
) -> pair<__tree_iterator_730f, bool> {
    __tree_b4ae___emplace_unique_1cb6_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_c02d9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut i32>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f4c3, bool> {
    __tree_b927___emplace_unique_d65e_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_10a9d(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f4c3, bool> {
    __tree_b927___emplace_unique_0cba_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_6a741(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_a210(
    p1: __priority_tag_1,
    __with_key: __tree_0a7e___emplace_unique_a656_Lambda_1078,
    p3: __tree_0a7e___emplace_unique_a656_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5447, bool> {
    __tree_0a7e___emplace_unique_a656_Lambda_1078::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_87386(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_fa54, bool> {
    __hash_table_b095___emplace_unique_ee6b_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_13a81(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_988f, bool> {
    __tree_dd3b___emplace_unique_2381_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_24d63(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_03f3, bool> {
    __tree_e42e___emplace_unique_7945_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_f3495(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
    __tree_5310___emplace_unique_e345_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_990f9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut u32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_2a48 {
    __hash_table_44bf___emplace_unique_b656_Lambda_792::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_d0ab8(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_105e(
    p1: __priority_tag_1,
    __with_key: __tree_dc5d___emplace_unique_fca6_Lambda_1078,
    p3: __tree_dc5d___emplace_unique_fca6_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut u32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_e863, bool> {
    __tree_dc5d___emplace_unique_fca6_Lambda_1078::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_36a65(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_d27c(
    p1: __priority_tag_1,
    __with_key: __tree_cd45___emplace_unique_7b15_Lambda_1078,
    p3: __tree_cd45___emplace_unique_7b15_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const usize>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5d76, bool> {
    __tree_cd45___emplace_unique_7b15_Lambda_1078::__Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_da85b(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_bd2f(
    p1: __priority_tag_1,
    __with_key: __tree_cd45___emplace_unique_09e0_Lambda_1078,
    p3: __tree_cd45___emplace_unique_09e0_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut usize>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5d76, bool> {
    __tree_cd45___emplace_unique_09e0_Lambda_1078::__Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_4b015(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_ded9(
    p1: __priority_tag_1,
    __with_key: __tree_461a___emplace_unique_49ca_Lambda_1078,
    p3: __tree_461a___emplace_unique_49ca_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_0c80, bool> {
    __tree_461a___emplace_unique_49ca_Lambda_1078::call_UseCounterFeature_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const Isolate_UseCounterFeature>(__tuple1),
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
    __tuple1: *mut __Cr_tuple_39ed7<*mut i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_2ed6 {
    __hash_table_02c7___emplace_unique_1f7a_Lambda_792::call_Type_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut Script_Type>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_Key_cccf(
    p1: __priority_tag_1,
    __with_key: __tree_2a69___emplace_unique_a716_Lambda_1078,
    p3: __tree_2a69___emplace_unique_a716_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut InterpreterState_Key>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_42c5, bool> {
    __tree_2a69___emplace_unique_a716_Lambda_1078::call_Key_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut InterpreterState_Key>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_ShuffleKey_cbea(
    p1: __priority_tag_1,
    __with_key: __tree_b22f___emplace_unique_3ea4_Lambda_1078,
    p3: __tree_b22f___emplace_unique_3ea4_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut u32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_33c5, bool> {
    __tree_b22f___emplace_unique_3ea4_Lambda_1078::call_ShuffleKey_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut ShuffleKey>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_f64_Lambda_Lambda_f64_ref(
    __with_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078,
    __without_key: __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090,
    __args: *const f64,
) -> pair<__tree_iterator_f64_cf1f, bool> {
    __try_key_extraction_impl_f64_fb6a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f32_Lambda_Lambda_f32_ref(
    __with_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078,
    __without_key: __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090,
    __args: *const f32,
) -> pair<__tree_iterator_f32_0d29, bool> {
    __try_key_extraction_impl_f32_424d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_11f3(
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __args: *const pair<i32, i32>,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_c236(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_27a8(
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_ref_Lambda,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_ref_Lambda,
    __args: *const pair<i32, i32>,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_d261(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_f80f(
    __with_key: __hash_table_efee___emplace_unique_c759_Lambda_792,
    __without_key: __hash_table_efee___emplace_unique_c759_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut i32>,
    __args_5: *mut __Cr_tuple_ae173,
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
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __args: *mut pair<i32, i32>,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_0e79(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_Lambda_pair_i32_i32(
    __with_key: __hash_table_89cd___emplace_unique_pair_i32_i32_Lambda,
    __without_key: __hash_table_89cd___emplace_unique_pair_const_i32_i32_Lambda,
    __args: *mut pair<i32, i32>,
) -> pair_2ed6 {
    __try_key_extraction_impl_i32_6383(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_0905(
    __with_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090,
    __args: *const i32,
    __args_4: *const i32,
) -> pair<__tree_iterator_730f, bool> {
    __try_key_extraction_impl_i32_57ae(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587(
    __with_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078,
    __without_key: __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090,
    __args: *const i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
    __try_key_extraction_impl_i32_5710(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_2e2f(
    __with_key: __tree_b927___emplace_unique_d65e_Lambda_1078,
    __without_key: __tree_b927___emplace_unique_d65e_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f4c3, bool> {
    __try_key_extraction_impl_i32_632b(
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5447, bool> {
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_730f, bool> {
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: *mut __Cr_tuple_39ed7<*mut i32>,
) -> pair<__tree_iterator_730f, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*mut i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f4c3, bool> {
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut i32>,
    __args_5: *mut __Cr_tuple_39ed7<*const i32>,
) -> pair<__tree_iterator_730f, bool> {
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
) -> pair<__tree_iterator_730f, bool> {
    __try_key_extraction_impl_i32_56c2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915(
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078,
    __without_key: __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090,
    __args: *mut i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
    __try_key_extraction_impl_i32_5bd7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_eb12(
    __with_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078,
    __without_key: __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090,
    __args: *mut pair<i32, i32>,
) -> pair<__tree_iterator_730f, bool> {
    __try_key_extraction_impl_i32_c6f5(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_331e(
    __with_key: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078,
    __without_key: __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> pair<__tree_iterator_5447, bool> {
    __try_key_extraction_impl_i32_1ffd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_Lambda_3a27(
    __with_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078,
    __without_key: __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090,
    __args: *mut pair<i32, Constant>,
) -> pair<__tree_iterator_e4d2, bool> {
    __try_key_extraction_impl_i32_1e5d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29(
    __with_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109,
    __without_key: __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122,
    __args: *mut i32,
) -> pair<__tree_iterator_i32_4dcd, bool> {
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
    __args: *const pair<i32, i32>,
) {
    __try_key_extraction_impl_i32_void_Lambda_a00e(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_i64_Lambda_Lambda_i64_ref(
    __with_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078,
    __without_key: __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090,
    __args: *const i64,
) -> pair<__tree_iterator_i64_2685, bool> {
    __try_key_extraction_impl_i64_3baf(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize_ref(
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078,
    __without_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090,
    __args: *const isize,
) -> pair<__tree_iterator_isize_eb40, bool> {
    __try_key_extraction_impl_isize_33dc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_Lambda_Lambda_isize(
    __with_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078,
    __without_key: __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090,
    __args: *mut isize,
) -> pair<__tree_iterator_isize_eb40, bool> {
    __try_key_extraction_impl_isize_d535(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_RuneRange_Lambda_2355(
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078,
    __without_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090,
    __args: *const RuneRange,
) -> pair<__tree_iterator_RuneRange_33a8, bool> {
    __try_key_extraction_impl_RuneRange_0b5d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_RuneRange_Lambda_af6b(
    __with_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078,
    __without_key: __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090,
    __args: *mut RuneRange,
) -> pair<__tree_iterator_RuneRange_33a8, bool> {
    __try_key_extraction_impl_RuneRange_bad6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i16_Lambda_Lambda_i16_ref(
    __with_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078,
    __without_key: __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090,
    __args: *const i16,
) -> pair<__tree_iterator_i16_fd76, bool> {
    __try_key_extraction_impl_i16_c4bd(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i8_Lambda_Lambda_i8_ref(
    __with_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078,
    __without_key: __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090,
    __args: *const i8,
) -> pair<__tree_iterator_i8_f7c6, bool> {
    __try_key_extraction_impl_i8_c465(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_db8c(
    __with_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_792,
    __without_key: __hash_table_92c2___emplace_unique_i8_ptr_ref_mutrtcvoid_Lambda_841,
    __args: *mut *const i8,
    __args_4: *mut *mut rt::c_void,
) -> pair<__hash_iterator_17f6, bool> {
    __try_key_extraction_impl_string_fe9d(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_38de(
    __with_key: __hash_table_b095___emplace_unique_ee6b_Lambda_792,
    __without_key: __hash_table_b095___emplace_unique_ee6b_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_fa54, bool> {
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
    __args: *mut pair<*mut i8, bool>,
) -> pair<__hash_iterator_8302, bool> {
    __try_key_extraction_impl_string_deec(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_0722(
    __with_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_792,
    __without_key: __hash_table_1c7b___emplace_unique_pair_const_string_i32_Lambda_841,
    __args: *mut pair_const_string_i32,
) -> pair<__hash_iterator_d41a, bool> {
    __try_key_extraction_impl_string_565c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_071b(
    __with_key: __hash_table_9907___emplace_unique_string_usize_Lambda_792,
    __without_key: __hash_table_9907___emplace_unique_string_usize_Lambda_841,
    __args: *mut basic_string<i8>,
    __args_4: *mut usize,
) -> pair<__hash_iterator_0631, bool> {
    __try_key_extraction_impl_string_7025(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_8728(
    __with_key: __tree_e42e___emplace_unique_7945_Lambda_1078,
    __without_key: __tree_e42e___emplace_unique_7945_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_03f3, bool> {
    __try_key_extraction_impl_string_69c4(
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
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_1821, bool> {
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
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_988f, bool> {
    __try_key_extraction_impl_string_de51(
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
    __args: *const basic_string<i8>,
    __args_4: *mut ModuleGraphTest_ExportSnapshot,
) -> pair<__tree_iterator_7924, bool> {
    __try_key_extraction_impl_string_4e4a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_ecb6(
    __with_key: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090,
    __args: *mut pair_const_string_i32,
) -> pair<__tree_iterator_988f, bool> {
    __try_key_extraction_impl_string_eda3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_c857(
    __with_key: __tree_e42e___emplace_unique_b86e_Lambda_1078,
    __without_key: __tree_e42e___emplace_unique_b86e_Lambda_1090,
    __args: *mut pair_const_string_CapturedOperation,
) -> pair<__tree_iterator_03f3, bool> {
    __try_key_extraction_impl_string_9e40(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_1745(
    __with_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1078,
    __without_key: __tree_adff___emplace_unique_pair_string_Value_Lambda_1090,
    __args: *mut pair_const_string_Value,
) -> pair<__tree_iterator_5292, bool> {
    __try_key_extraction_impl_string_65be(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_e0cd(
    __with_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078,
    __without_key: __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090,
    __args: *mut basic_string<i8>,
    __args_4: *mut Global<Module>,
) -> pair<__tree_iterator_9bf2, bool> {
    __try_key_extraction_impl_string_8da9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string(
    __with_key: __tree_string_0721___emplace_unique_string_Lambda_1078,
    __without_key: __tree_string_0721___emplace_unique_string_Lambda_1090,
    __args: *mut basic_string<i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __try_key_extraction_impl_string_3501(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_2160(
    __with_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109,
    __without_key: __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122,
    __args: *mut pair_const_string_Value,
) -> pair<__tree_iterator_5292, bool> {
    __try_key_extraction_impl_string_033d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string_ref(
    __with_key: __tree_string_0721___insert_range_unique_402a_Lambda_1186,
    __without_key: __tree_string_0721___insert_range_unique_402a_Lambda_1202,
    __args: *const basic_string<i8>,
) {
    __try_key_extraction_impl_string_void_b589(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_u8_Lambda_Lambda_u8_ref(
    __with_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078,
    __without_key: __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090,
    __args: *const u8,
) -> pair<__tree_iterator_u8_07f8, bool> {
    __try_key_extraction_impl_u8_9ab6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u32_Lambda_b117(
    __with_key: __hash_table_44bf___emplace_unique_b656_Lambda_792,
    __without_key: __hash_table_44bf___emplace_unique_b656_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut u32>,
    __args_5: *mut __Cr_tuple_ae173,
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_e863, bool> {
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
) -> pair<__tree_iterator_u32_7c70, bool> {
    __try_key_extraction_impl_u32_e010(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u64_Lambda_Lambda_u64_ref(
    __with_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078,
    __without_key: __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090,
    __args: *const u64,
) -> pair<__tree_iterator_u64_778a, bool> {
    __try_key_extraction_impl_u64_3917(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_390f(
    __with_key: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_792,
    __without_key: __hash_table_4677___emplace_unique_pair_const_usize_string_Lambda_841,
    __args: *mut pair_const_usize_string,
) -> pair<__hash_iterator_677f, bool> {
    __try_key_extraction_impl_usize_8d18(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_8056(
    __with_key: __tree_cd45___emplace_unique_7b15_Lambda_1078,
    __without_key: __tree_cd45___emplace_unique_7b15_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const usize>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5d76, bool> {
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
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut usize>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_5d76, bool> {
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
) -> pair<__tree_iterator_ae44, bool> {
    __try_key_extraction_impl_usize_d464(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_7bb9(
    __with_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078,
    __without_key: __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090,
    __args: *mut usize,
    __args_4: *mut MoveOnlyType<usize>,
) -> pair<__tree_iterator_ae44, bool> {
    __try_key_extraction_impl_usize_8aa9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528(
    __with_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078,
    __without_key: __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090,
    __args: *mut usize,
) -> pair<__tree_iterator_usize_c8e3, bool> {
    __try_key_extraction_impl_usize_34d0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab(
    __with_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078,
    __without_key: __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090,
    __args: *mut usize,
) -> pair<__tree_iterator_usize_c8e3, bool> {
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
    __with_key: __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078_bba45,
    __without_key: __Cr___tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090_396be,
    __args: *const u16,
) -> pair<__tree_iterator_u16_be7a, bool> {
    __try_key_extraction_impl_u16_a5ba(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_311d(
    __with_key: __tree_461a___emplace_unique_49ca_Lambda_1078,
    __without_key: __tree_461a___emplace_unique_49ca_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_0c80, bool> {
    __try_key_extraction_impl_ded9(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_AddressRegion_7330(
    __with_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186,
    __without_key: __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202,
    __args: *const AddressRegion,
) {
    __try_key_extraction_impl_AddressRegion_026a(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_abd0(
    __with_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078,
    __without_key: __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090,
    __args: *mut MachineRepresentation,
    __args_4: *const i32,
) -> pair<__tree_iterator_a877, bool> {
    __try_key_extraction_impl_8f35(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_069b(
    __with_key: __tree_5dee___insert_range_unique_3453_Lambda_1186,
    __without_key: __tree_5dee___insert_range_unique_3453_Lambda_1202,
    __args: *const pair<u8, i32>,
) {
    __try_key_extraction_impl_dfdc(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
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
    __args_4: *mut __Cr_tuple_39ed7<*mut i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_2ed6 {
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
) -> pair<__tree_iterator_Tagged_Smi_4960, bool> {
    __try_key_extraction_impl_Tagged_Smi_6d67(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_2978(
    __with_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078,
    __without_key: __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090,
    __args: *const InstructionOperand,
) -> pair<__tree_iterator_9011, bool> {
    __try_key_extraction_impl_4946(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_6f8d(
    __with_key: __tree_eda1___emplace_unique_963e_Lambda_1078,
    __without_key: __tree_eda1___emplace_unique_963e_Lambda_1090,
    __args: *mut pair<InstructionOperand, u8>,
) -> pair<__tree_iterator_b2cb, bool> {
    __try_key_extraction_impl_592d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Key_Lambda_83ab(
    __with_key: __tree_2a69___emplace_unique_a716_Lambda_1078,
    __without_key: __tree_2a69___emplace_unique_a716_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut InterpreterState_Key>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_42c5, bool> {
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
) -> pair<__hash_iterator___hash_node_OpIndex_void_ptr_ptr, bool> {
    __try_key_extraction_impl_OpIndex_7360(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_OpIndex_Lambda_d9f6(
    __with_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078,
    __without_key: __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090,
    __args: *const OpIndex,
) -> pair<__tree_iterator_OpIndex_7dd7, bool> {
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
) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
    __try_key_extraction_impl_NodeType_df3b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_4889(
    __with_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_792,
    __without_key: __hash_table_1023___emplace_unique_CanonicalTypeIndex_ref_Lambda_841,
    __args: *const CanonicalTypeIndex,
) -> pair<__hash_iterator_c526, bool> {
    __try_key_extraction_impl_03e6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_ShuffleKey_4a5a(
    __with_key: __tree_b22f___emplace_unique_3ea4_Lambda_1078,
    __without_key: __tree_b22f___emplace_unique_3ea4_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_33c5, bool> {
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
