// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_persistent_handle::Global_Module;
use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_i8_array_string,
    __lazy_synth_three_way_comparator_less_string_string, __lazy_synth_three_way_comparator_less_string_string_string,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_string};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
use crate::src::builtins::copies::lib::__tree::{__tree_dd3b, __tree_iterator_988f};
use crate::src::builtins::copies::lib::__utility::pair::pair_a98b;
use crate::src::builtins::copies::lib::map::{__map_value_compare_string_e15c, map_string_i32};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::copies::lib::__functional::operations::{less_u32, less_usize};
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_1a9a, __static_fancy_pointer_cast_5ab5, __static_fancy_pointer_cast_892b,
    __static_fancy_pointer_cast_c791, pointer_traits_65db,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_vector_i32;
use crate::src::copies::lib::__tree::{
    __tree_22e9, __tree_6128, __tree_6390, __tree_6a1b, __tree_a9f2, __tree_b4ae, __tree_b5e7,
    __tree_const_iterator_5da7, __tree_d40f, __tree_dc5d, __tree_f4a3, __tree_iterator_0c80, __tree_iterator_730f,
    __tree_iterator_e863, __tree_node_0184, __tree_node_9f1a, __tree_node_b6f5, __tree_node_c9a1,
    op_eq___tree_iterator_730f_ref,
};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string, __lazy_synth_three_way_comparator_less_i32_i32,
    __lazy_synth_three_way_comparator_less_usize_usize,
};
use crate::src::copies::lib::__utility::pair::{
    pair_b5d2, pair_const_AstRawString_ptr_Entry_ptr, pair_const_AstRawString_ptr_Location, pair_const_i32_Constant,
    pair_const_i32_i32, pair_const_string_i32, pair_const_u32_i32,
};
use crate::src::copies::lib::__vector::vector::{vector_pair_u32_CallTargetVector, vector_pair_u32_u8};
use crate::src::copies::lib::array::array_i8_16;
use crate::src::copies::lib::map::{
    CompilationPriorities, __map_const_iterator_7d36, __map_const_iterator_e014, __map_iterator_8192,
    __map_iterator_b74a, __map_value_compare_c6e9, __map_value_compare_i32_pair_const_i32_i32_less_i32,
    __map_value_compare_u32_pair_const_u32_i32_less_u32, map_40e3, map_7e33, map_b801, map_ff67, map_i32_i32,
    map_i32_i32_less_i32_9142, map_u32_8547, map_u32_i32, map_u32_vector_pair_u32_u8, multimap_c7b2,
};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e, __Cr_forward_as_tuple_i32_ref_i32_ref_1154_da72c,
    __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e, forward_as_tuple_i32, forward_as_tuple_string_ref,
    forward_as_tuple_u32, forward_as_tuple_usize,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::torque::copies::lib::__tree::{__tree_5310, __tree_iterator_1821, __tree_node_c7d7};
use crate::src::torque::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
};
use crate::src::torque::copies::lib::__utility::pair::pair_const_string_JsonValue;
use crate::src::torque::copies::lib::map::{
    JsonObject, __lazy_synth_three_way_comparator_17bf, __lazy_synth_three_way_comparator_225d,
    __lazy_synth_three_way_comparator_6551, __lazy_synth_three_way_comparator_6ea1,
    __lazy_synth_three_way_comparator_a800, __map_value_compare_string_5280, __map_value_compare_string_ece2,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::common::copies::lib::__tree::{
    __tree_const_iterator_c4c2, __tree_iterator_8063, op_eq___tree_const_iterator_c4c2_ref,
};
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_u32;
use crate::test_::common::copies::lib::map::{
    __map_const_iterator_5f6e, __map_value_compare_i32_pair_const_i32_u32_less_i32,
};
use crate::test_::unittests::base::smallmap_unittest::{MoveOnlyType_i32, MoveOnlyType_usize};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_7254, equal_ad48};
use crate::test_::unittests::copies::lib::__functional::operations::{
    less_CrashKeyId, less_Key, less_MachineRepresentation, less_ShuffleKey, less_UseCounterFeature,
};
use crate::test_::unittests::copies::lib::__iterator::erase_if_container::{
    __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_55b7b,
    __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_bacb5,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_7543, pointer_traits_13d8, pointer_traits_2cc1, pointer_traits_4f1c,
    pointer_traits_8d4f, pointer_traits_92d6, pointer_traits_96b0, pointer_traits_96de,
    pointer_traits_const_pair_const_Key_Key_ptr, pointer_traits_const_pair_const_i32_u32_ptr,
    pointer_traits_const_pair_const_u32_i32_ptr, pointer_traits_d092, pointer_traits_e6a3, pointer_traits_ebf6,
    pointer_traits_f17e, pointer_traits_f1da, pointer_traits_pair_const_Key_Key_ptr,
    pointer_traits_pair_const_i32_Block_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_GcHistogram;
use crate::test_::unittests::copies::lib::__tree::{
    __tree_0a7e, __tree_0e98, __tree_2456, __tree_2a69, __tree_36c3, __tree_461a, __tree_5370, __tree_5374,
    __tree_5dee, __tree_7d21, __tree_8ae9, __tree_a712, __tree_adff, __tree_b22f, __tree_b927, __tree_c771,
    __tree_c869, __tree_cd45, __tree_const_iterator_17de, __tree_const_iterator_2fb6, __tree_const_iterator_6732,
    __tree_const_iterator_8b6e, __tree_const_iterator_9e97, __tree_const_iterator_b51b, __tree_const_iterator_b957,
    __tree_const_iterator_badc, __tree_const_iterator_d3b5, __tree_const_iterator_da4d, __tree_const_iterator_f0c6,
    __tree_const_iterator_f7b5, __tree_d0de, __tree_e42e, __tree_ea3b, __tree_ec7b, __tree_eda1, __tree_f332,
    __tree_f6fe, __tree_iterator_00d9, __tree_iterator_03f3, __tree_iterator_1ae8, __tree_iterator_33c5,
    __tree_iterator_35ef, __tree_iterator_42c5, __tree_iterator_5040, __tree_iterator_5292, __tree_iterator_5447,
    __tree_iterator_5d76, __tree_iterator_7924, __tree_iterator_7f32, __tree_iterator_94fa, __tree_iterator_9bf2,
    __tree_iterator_a5d0, __tree_iterator_a877, __tree_iterator_ae44, __tree_iterator_b035, __tree_iterator_b2cb,
    __tree_iterator_dbbf, __tree_iterator_e4d2, __tree_iterator_f4c3, op_eq___tree_const_iterator_17de_ref,
    op_eq___tree_const_iterator_8b6e_ref, op_eq___tree_iterator_35ef_ref, op_eq___tree_iterator_5040_ref,
    op_eq___tree_iterator_7924_ref, op_eq___tree_iterator_9bf2_ref, op_eq___tree_iterator_ae44_ref,
    op_eq___tree_iterator_b035_ref, op_ne___tree_const_iterator_17de_ref, op_ne___tree_const_iterator_6732_ref,
    op_ne___tree_const_iterator_9e97_ref, op_ne___tree_const_iterator_b957_ref, op_ne___tree_const_iterator_badc_ref,
    op_ne___tree_const_iterator_da4d_ref, op_ne___tree_const_iterator_f0c6_ref, op_ne___tree_iterator_35ef_ref,
    op_ne___tree_iterator_42c5_ref, op_ne___tree_iterator_5d76_ref, op_ne___tree_iterator_94fa_ref,
    op_ne___tree_iterator_9bf2_ref, op_ne___tree_iterator_b2cb_ref,
};
use crate::test_::unittests::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911, __lazy_compare_result_1dce,
    __lazy_compare_result_less_0e11, __lazy_compare_result_less_8df6, __lazy_compare_result_less_Key_Key,
    __lazy_compare_result_less_ShuffleKey_ShuffleKey, __lazy_synth_three_way_comparator_a594,
    __lazy_synth_three_way_comparator_less_82a2, __lazy_synth_three_way_comparator_less_Key_Key,
    __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey, __lazy_synth_three_way_comparator_less_ab7b,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0841, pair_1a71, pair_21b3, pair_2a92, pair_362a, pair_391d, pair_4185, pair_5efc, pair_6dad, pair_7553,
    pair_81b1, pair_8ffd, pair_9053, pair_998d, pair_abeb, pair_ad1f, pair_b2ed, pair_c1c7,
    pair_const_CrashKeyId_string, pair_const_Key_Key, pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4,
    pair_const_UseCounterFeature_i32, pair_const_i32_Block_ptr, pair_const_i32_MoveOnlyType_i32,
    pair_const_i32_MutablePage_ptr, pair_const_i32_string, pair_const_string_5cdf, pair_const_string_9b1d,
    pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation, pair_const_string_ExportSnapshot,
    pair_const_string_Global_Module, pair_const_string_Value, pair_const_usize_MoveOnlyType_usize,
    pair_const_usize_bool, pair_edce, pair_i32_Constant, pair_string_CanonicalTypeIndex, pair_string_Value,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_AllocatedOperand, vector_ConstantOperand};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_51ba, initializer_list_ae3b, initializer_list_pair_const_i32_i32,
};
use crate::test_::unittests::copies::lib::tuple::{
    forward_as_tuple_Key, forward_as_tuple_MachineRepresentation_ref, forward_as_tuple_ShuffleKey,
    forward_as_tuple_UseCounterFeature_ref,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::ZoneAllocator_pair_const_i32_u32;
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_212,
    KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_212,
};
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_c712 {
    pub _empty: u8,
}

impl __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign___map_value_compare_i32_pair_const_i32_i32_less_c4e6c(
        this: *mut Self,
        mut p1: Self,
    ) -> *mut Self {
        less_i32::__Cr_op_assign_less_i32_ref_843cc(this as *mut less_i32, *(&raw mut p1 as *mut less_i32));
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___map_value_compare_i32_pair_const_i32_i32_less_732a6(
        this: *mut Self,
        mut p1: Self,
    ) -> *mut Self {
        less_i32::__Cr_op_assign_less_i32_ref_49eb9(this as *mut less_i32, *(&raw mut p1 as *mut less_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_ae81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_string_less {
    pub _empty: u8,
}

impl __map_value_compare_i32_pair_const_i32_u32_less_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_i32::__Cr_op_assign_less_i32_ref_843cc(this as *mut less_i32, *(&raw mut p1 as *mut less_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b421 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_dc6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_6246 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_34e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_a580 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_Constant_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_f508 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_c31f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f113 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_9c54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_fd27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f072 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_f17d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_0b4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_6397 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_0e1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_3fd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_a5b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_515c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_91a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_54a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_e9a3 {
    pub _empty: u8,
}

impl __map_value_compare_u32_pair_const_u32_i32_less_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u32::__Cr_op_assign_less_u32_ref_a6405(this as *mut less_u32, *(&raw mut p1 as *mut less_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_60a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_pair_const_usize_bool_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_9fd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_4429 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_CrashKeyId_5619 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_07af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_82ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_031b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_b2bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_64dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_62c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_1076 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_5c49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_7acf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Key_pair_const_Key_Key_less_Key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Key_pair_const_Key_Key_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ShuffleKey_4be5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ShuffleKey_cbe1 {
    pub _empty: u8,
}

impl __map_value_compare_i32_pair_const_i32_string_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_dc6a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_34e6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_Constant_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_c31f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_9c54 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f072 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_0b4d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_0e1e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_a5b3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_91a7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5280 {
    #[inline]
    pub unsafe fn __Cr_new_70abc() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_e9a3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_pair_const_usize_bool_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_4429 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_82ae {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_b2bd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_62c0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_5c49 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Key_pair_const_Key_Key_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ShuffleKey_cbe1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_c712 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_ae81 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b421 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_6246 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_a580 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_f508 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f113 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_fd27 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_f17d {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_6397 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_3fd5 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_515c {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_54a2 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_60a3 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_9fd6 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_CrashKeyId_5619 {
    #[inline]
    pub unsafe fn new(__c: less_CrashKeyId) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_07af {
    #[inline]
    pub unsafe fn new(__c: less_UseCounterFeature) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_031b {
    #[inline]
    pub unsafe fn new(__c: less_MachineRepresentation) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_64dd {
    #[inline]
    pub unsafe fn new(__c: less_MachineRepresentation) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_1076 {
    #[inline]
    pub unsafe fn new(__c: less_MachineRepresentation) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_7acf {
    #[inline]
    pub unsafe fn new(__c: CompareOperandModuloType) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Key_pair_const_Key_Key_less_Key {
    #[inline]
    pub unsafe fn new(__c: less_Key) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ShuffleKey_4be5 {
    #[inline]
    pub unsafe fn new(__c: less_ShuffleKey) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_string_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_dc6a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_34e6 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_Constant_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_c31f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_9c54 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_f072 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_0b4d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_0e1e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_a5b3 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_91a7 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_ece2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_string { this as *const less_string }
}

impl __map_value_compare_string_5280 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_156f2(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_e9a3 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_pair_const_usize_bool_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_4429 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_82ae {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_b2bd {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_62c0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_5c49 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_7acf {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const CompareOperandModuloType {
        this as *const CompareOperandModuloType
    }
}

impl __map_value_compare_Key_pair_const_Key_Key_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ShuffleKey_cbe1 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_CrashKeyId_5619 {
    #[inline]
    pub unsafe fn call(
        mut self,
        __x: *const pair_const_CrashKeyId_string,
        __y: *const pair_const_CrashKeyId_string,
    ) -> bool {
        (*(&raw mut self as *const less_CrashKeyId)).call((*__x).first, (*__y).first)
    }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn call_pair_const_AstRawString_ptr_Entry_ptr_ref_AstRa(
        this: *const Self,
        __x: pair_const_AstRawString_ptr_Entry_ptr,
        __y: *const AstRawString,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x.first,
            __y,
        )
    }
}

impl __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_i32_i32, __y: i32) -> bool {
        (*(&raw mut self as *const less_i32)).__Cr_call_i32_ref_i32_ref_const_d4e36(__x.first, __y)
    }
}

impl __map_value_compare_string_f113 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_Value, __y: *const string) -> bool {
        (*(&raw mut self as *const less_string))
            .__Cr_call_string_ref_string_ref_const_a9e2f(&raw const (*__x).first, __y)
    }
}

impl __map_value_compare_031b {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_MachineRepresentation_i32, __y: MachineRepresentation) -> bool {
        (*(&raw mut self as *const less_MachineRepresentation)).call(__x.first, __y)
    }
}

impl __map_value_compare_ShuffleKey_4be5 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_ShuffleKey_6bb4, __y: ShuffleKey) -> bool {
        (*(&raw mut self as *const less_ShuffleKey)).call((*__x).first, __y)
    }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __x: *const AstRawString,
        __y: pair_const_AstRawString_ptr_Entry_ptr,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x,
            __y.first,
        )
    }
}

impl __map_value_compare_string_f113 {
    #[inline]
    pub unsafe fn call_string_ref(mut self, __x: *const string, __y: *const pair_const_string_Value) -> bool {
        (*(&raw mut self as *const less_string))
            .__Cr_call_string_ref_string_ref_const_a9e2f(__x, &raw const (*__y).first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_17ed {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5a9e {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a161 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_99e1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8060 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d5cd {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_dd60 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_09de {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_30fb {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7f9b {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_520e {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5531 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d5f9 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1639 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6095 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6f09 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f4ef {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4701 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_78b1 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ee97 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_01d1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4ab9 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9fa7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a6eb {
    pub __comp_: __lazy_synth_three_way_comparator_less_82a2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b5b6 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ab7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2194 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ab7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_75f2 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ab7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_dc40 {
    pub __comp_: __lazy_synth_three_way_comparator_a594,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9876 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Key_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3cb9 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey,
}

impl __lazy_synth_three_way_comparator_17ed {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_string_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_string_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5a9e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_dc6a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_dc6a::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_a161 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_34e6) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_34e6::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_99e1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_Constant_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_Constant_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8060 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_c31f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_c31f::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_d5cd {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_9c54) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_9c54::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_dd60 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e15c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_e15c::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_09de {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_f072) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string::new(
                *__map_value_compare_string_f072::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_30fb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_f072) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_f072::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7f9b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_0b4d) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_0b4d::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_520e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_0e1e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_0e1e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5531 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_a5b3) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497::new(
                *__map_value_compare_string_a5b3::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d5f9 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_a5b3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_a5b3::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1639 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_91a7) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_91a7::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6095 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_ece2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string_string::__Cr_new_less_string_ref_41528(
                *__map_value_compare_string_ece2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6f09 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f4ef {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6551 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_4f48d(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_new_less_ref_82a73(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a800 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_f8611(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a::__Cr_new_less_ref_9bada(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_225d {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_10536(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8::__Cr_new_less_ref_47586(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4701 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_17bf {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_bec8c(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60::__Cr_new_less_ref_32b17(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_78b1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_ee97 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_5280) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497::new(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6ea1 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_5280_ref_fcc77(
        __comp: *const __map_value_compare_string_5280,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_5280::__Cr_key_comp_const_156f2(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_01d1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_e9a3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_e9a3::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4ab9 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_pair_const_usize_bool_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_pair_const_usize_bool_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9fa7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_4429) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_4429::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a6eb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_82ae) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_82a2::new(__map_value_compare_82ae::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_b5b6 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_b2bd) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ab7b::new(__map_value_compare_b2bd::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_2194 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_62c0) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ab7b::new(__map_value_compare_62c0::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_75f2 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_5c49) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ab7b::new(__map_value_compare_5c49::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_dc40 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_7acf) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_a594::new(__map_value_compare_7acf::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_9876 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Key_pair_const_Key_Key_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Key_Key::new(
                __map_value_compare_Key_pair_const_Key_Key_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3cb9 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ShuffleKey_cbe1) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey::new(
                __map_value_compare_ShuffleKey_cbe1::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_17ed {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair_const_i32_string) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_5a9e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_MoveOnlyType_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_a161 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_MutablePage_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_99e1 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair_const_i32_Constant) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_8060 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_Block_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_d5cd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_Value,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_dd60 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_09de {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const i8,
        __rhs: *const pair_const_string_9b1d,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_i8_ptr_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_30fb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_9b1d,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_7f9b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_5cdf,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_520e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_ExportSnapshot,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5531 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 9],
        __rhs: *const pair_const_string_Global_Module,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_d5f9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_Global_Module,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_1639 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_CapturedOperation,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_6095 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string_string::__Cr_call_string_ref_string_ref_6e2cb(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_6f09 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 19],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_f4ef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 23],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_6551 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_8be4d(
        this: *const Self,
        __lhs: *const [i8; 3],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_call_i8_array_ref_string_ref_f4840(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_a800 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_b0d1d(
        this: *const Self,
        __lhs: *const [i8; 4],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a::__Cr_call_i8_array_ref_string_ref_d0da5(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_225d {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_4daa1(
        this: *const Self,
        __lhs: *const [i8; 5],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8::__Cr_call_i8_array_ref_string_ref_67554(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_4701 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 6],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_17bf {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_1a70f(
        this: *const Self,
        __lhs: *const [i8; 7],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60::__Cr_call_i8_array_ref_string_ref_58958(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_78b1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 8],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_ee97 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 9],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_6ea1 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_JsonValue_ref_cons_9badd(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_01d1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_CanonicalTypeIndex,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_4ab9 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_bool) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_9fa7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_MoveOnlyType_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_a6eb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Isolate_UseCounterFeature,
        __rhs: *const pair_const_UseCounterFeature_i32,
    ) -> __lazy_compare_result_less_0e11 {
        __lazy_synth_three_way_comparator_less_82a2::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_b5b6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MachineRepresentation,
        __rhs: *const pair_const_MachineRepresentation_i32,
    ) -> __lazy_compare_result_less_8df6 {
        __lazy_synth_three_way_comparator_less_ab7b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_2194 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MachineRepresentation,
        __rhs: *const pair_362a,
    ) -> __lazy_compare_result_less_8df6 {
        __lazy_synth_three_way_comparator_less_ab7b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_75f2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MachineRepresentation,
        __rhs: *const pair_0841,
    ) -> __lazy_compare_result_less_8df6 {
        __lazy_synth_three_way_comparator_less_ab7b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_dc40 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InstructionOperand,
        __rhs: *const pair_ad1f,
    ) -> __lazy_compare_result_1dce {
        __lazy_synth_three_way_comparator_a594::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9876 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InterpreterState_Key,
        __rhs: *const pair_const_Key_Key,
    ) -> __lazy_compare_result_less_Key_Key {
        __lazy_synth_three_way_comparator_less_Key_Key::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3cb9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const ShuffleKey,
        __rhs: *const pair_const_ShuffleKey_6bb4,
    ) -> __lazy_compare_result_less_ShuffleKey_ShuffleKey {
        __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_af62 {
    pub __i_: __tree_iterator_8063,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_72d2 {
    pub __i_: __tree_iterator_5447,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ae25 {
    pub __i_: __tree_iterator_94fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_fbad {
    pub __i_: __tree_iterator_e4d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_2351 {
    pub __i_: __tree_iterator_00d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_66a8 {
    pub __i_: __tree_iterator_5292,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c7a0 {
    pub __i_: __tree_iterator_5040,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c48a {
    pub __i_: __tree_iterator_7924,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_63d6 {
    pub __i_: __tree_iterator_9bf2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0d1f {
    pub __i_: __tree_iterator_03f3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1f0f {
    pub __i_: __tree_iterator_1ae8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_25b9 {
    pub __i_: __tree_iterator_5d76,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_b80f {
    pub __i_: __tree_iterator_ae44,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_78b5 {
    pub __i_: __tree_iterator_7f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_80fc {
    pub __i_: __tree_iterator_a877,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_7356 {
    pub __i_: __tree_iterator_b035,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_64c2 {
    pub __i_: __tree_iterator_35ef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f3a7 {
    pub __i_: __tree_iterator_b2cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_08e4 {
    pub __i_: __tree_iterator_42c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6e6a {
    pub __i_: __tree_iterator_33c5,
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_730f::new() } }
}

impl __map_iterator_72d2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_5447::new() } }
}

impl __map_iterator_2351 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_00d9::new() } }
}

impl __map_iterator_0d1f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_03f3::new() } }
}

impl __map_iterator_b80f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_ae44::new() } }
}

impl __map_iterator_af62 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8063) -> Self { Self { __i_: __i } }
}

impl __map_iterator_72d2 {
    #[inline]
    pub unsafe fn new___tree_iterator_5447(__i: __tree_iterator_5447) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ae25 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_94fa) -> Self { Self { __i_: __i } }
}

impl __map_iterator_fbad {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e4d2) -> Self { Self { __i_: __i } }
}

impl __map_iterator_2351 {
    #[inline]
    pub unsafe fn new___tree_iterator_00d9(__i: __tree_iterator_00d9) -> Self { Self { __i_: __i } }
}

impl __map_iterator_66a8 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5292) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c7a0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5040) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c48a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7924) -> Self { Self { __i_: __i } }
}

impl __map_iterator_63d6 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_9bf2) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0d1f {
    #[inline]
    pub unsafe fn new___tree_iterator_03f3(__i: __tree_iterator_03f3) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1f0f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_1ae8) -> Self { Self { __i_: __i } }
}

impl __map_iterator_25b9 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5d76) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b80f {
    #[inline]
    pub unsafe fn new___tree_iterator_ae44(__i: __tree_iterator_ae44) -> Self { Self { __i_: __i } }
}

impl __map_iterator_78b5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7f32) -> Self { Self { __i_: __i } }
}

impl __map_iterator_80fc {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a877) -> Self { Self { __i_: __i } }
}

impl __map_iterator_7356 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_b035) -> Self { Self { __i_: __i } }
}

impl __map_iterator_64c2 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_35ef) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f3a7 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_b2cb) -> Self { Self { __i_: __i } }
}

impl __map_iterator_08e4 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_42c5) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6e6a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_33c5) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ae25 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_MutablePage_ptr {
        __tree_iterator_94fa::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0d1f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CapturedOperation {
        __tree_iterator_03f3::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_b74a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_i32 {
        __tree_iterator_0c80::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_25b9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_bool {
        __tree_iterator_5d76::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_ae25 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_MutablePage_ptr {
        pointer_traits_e6a3::pointer_to(__tree_iterator_94fa::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_2351 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Block_ptr {
        pointer_traits_pair_const_i32_Block_ptr_ptr::pointer_to(__tree_iterator_00d9::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_c7a0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_9b1d {
        pointer_traits_13d8::pointer_to(__tree_iterator_5040::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_c48a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_ExportSnapshot {
        pointer_traits_f1da::pointer_to(__tree_iterator_7924::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_63d6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_Global_Module {
        pointer_traits_96de::pointer_to(__tree_iterator_9bf2::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_1f0f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_CanonicalTypeIndex {
        pointer_traits_2cc1::pointer_to(__tree_iterator_1ae8::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_b80f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_MoveOnlyType_usize {
        pointer_traits_8d4f::pointer_to(__tree_iterator_ae44::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_80fc {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_MachineRepresentation_i32 {
        pointer_traits_4f1c::pointer_to(__tree_iterator_a877::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_7356 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_362a {
        pointer_traits_96b0::pointer_to(__tree_iterator_b035::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_64c2 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_0841 {
        pointer_traits_f17e::pointer_to(__tree_iterator_35ef::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f3a7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_ad1f {
        pointer_traits_d092::pointer_to(__tree_iterator_b2cb::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_08e4 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Key_Key {
        pointer_traits_pair_const_Key_Key_ptr::pointer_to(__tree_iterator_42c5::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ae25 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_94fa::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0d1f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_03f3::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_b74a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_0c80::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_25b9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5d76::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_08e4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_42c5::op_inc(&raw mut (*this).__i_);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___map_iterator_64c2_ref(__x: __map_iterator_64c2, __y: __map_iterator_64c2) -> bool {
    op_eq___tree_iterator_35ef_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_7356_ref(__x: __map_iterator_7356, __y: __map_iterator_7356) -> bool {
    op_eq___tree_iterator_b035_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c7a0_ref(__x: __map_iterator_c7a0, __y: __map_iterator_c7a0) -> bool {
    op_eq___tree_iterator_5040_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_b80f_ref(__x: __map_iterator_b80f, __y: __map_iterator_b80f) -> bool {
    op_eq___tree_iterator_ae44_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_8192_ref(__x: __map_iterator_8192, __y: __map_iterator_8192) -> bool {
    op_eq___tree_iterator_730f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c48a_ref(__x: __map_iterator_c48a, __y: __map_iterator_c48a) -> bool {
    op_eq___tree_iterator_7924_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_63d6_ref(__x: __map_iterator_63d6, __y: __map_iterator_63d6) -> bool {
    op_eq___tree_iterator_9bf2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_0d1f, __y: __map_iterator_0d1f) -> bool {
    crate::test_::unittests::copies::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_b74a_ref(__x: __map_iterator_b74a, __y: __map_iterator_b74a) -> bool {
    crate::test_::unittests::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_64c2_ref(__x: __map_iterator_64c2, __y: __map_iterator_64c2) -> bool {
    op_ne___tree_iterator_35ef_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_08e4, __y: __map_iterator_08e4) -> bool {
    op_ne___tree_iterator_42c5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_25b9_ref(__x: __map_iterator_25b9, __y: __map_iterator_25b9) -> bool {
    op_ne___tree_iterator_5d76_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f3a7_ref(__x: __map_iterator_f3a7, __y: __map_iterator_f3a7) -> bool {
    op_ne___tree_iterator_b2cb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ae25_ref(__x: __map_iterator_ae25, __y: __map_iterator_ae25) -> bool {
    op_ne___tree_iterator_94fa_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_63d6_ref(__x: __map_iterator_63d6, __y: __map_iterator_63d6) -> bool {
    op_ne___tree_iterator_9bf2_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_0485 {
    pub __i_: __tree_const_iterator_8b6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_7e62 {
    pub __i_: __tree_const_iterator_6732,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_543d {
    pub __i_: __tree_const_iterator_b957,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_2d2f {
    pub __i_: __tree_const_iterator_d3b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_224d {
    pub __i_: __tree_const_iterator_da4d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_051a {
    pub __i_: __tree_const_iterator_9e97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_fd7f {
    pub __i_: __tree_const_iterator_badc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_d578 {
    pub __i_: __tree_const_iterator_f0c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_7125 {
    pub __i_: __tree_const_iterator_17de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_602f {
    pub __i_: __tree_const_iterator_2fb6,
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_5da7::new() } }
}

impl __map_const_iterator_5f6e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_c4c2::new() } }
}

impl __map_const_iterator_0485 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_8b6e::new() } }
}

impl __map_const_iterator_2d2f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_d3b5::new() } }
}

impl __map_const_iterator_0485 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_8b6e(__i: __tree_const_iterator_8b6e) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7e62 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_6732(__i: __tree_const_iterator_6732) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_543d {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_b957) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_2d2f {
    #[inline]
    pub unsafe fn new___tree_const_iterator_d3b5(__i: __tree_const_iterator_d3b5) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_224d {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_da4d) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_051a {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_9e97) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_fd7f {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_badc) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_d578 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_f0c6) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7125 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_17de) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7e62 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_66a8) -> Self { Self { __i_: __tree_const_iterator_6732::new(__i.__i_) } }
}

impl __map_const_iterator_602f {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_6e6a) -> Self { Self { __i_: __tree_const_iterator_2fb6::new(__i.__i_) } }
}

impl __map_const_iterator_7e62 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Value {
        __tree_const_iterator_6732::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_543d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Global_Module {
        __tree_const_iterator_b957::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_224d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_CanonicalTypeIndex {
        __tree_const_iterator_da4d::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_fd7f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_UseCounterFeature_i32 {
        __tree_const_iterator_badc::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_d578 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_MachineRepresentation_i32 {
        __tree_const_iterator_f0c6::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_7125 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Key_Key {
        __tree_const_iterator_17de::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_5f6e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_u32 {
        pointer_traits_const_pair_const_i32_u32_ptr::pointer_to(__tree_const_iterator_c4c2::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_0485 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_Constant {
        pointer_traits_65db::pointer_to(__tree_const_iterator_8b6e::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_2d2f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_CapturedOperation {
        pointer_traits_ebf6::pointer_to(__tree_const_iterator_d3b5::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_051a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_i32 {
        pointer_traits_const_pair_const_u32_i32_ptr::pointer_to(__tree_const_iterator_9e97::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_7125 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_Key_Key {
        pointer_traits_const_pair_const_Key_Key_ptr::pointer_to(__tree_const_iterator_17de::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_602f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_ShuffleKey_6bb4 {
        pointer_traits_92d6::pointer_to(__tree_const_iterator_2fb6::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_7e62 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_6732::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_543d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_b957::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_224d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_da4d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_fd7f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_badc::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_d578 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_f0c6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_7125 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_17de::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_0485_ref(
    __x: __map_const_iterator_0485,
    __y: __map_const_iterator_0485,
) -> bool {
    op_eq___tree_const_iterator_8b6e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_7125_ref(
    __x: __map_const_iterator_7125,
    __y: __map_const_iterator_7125,
) -> bool {
    op_eq___tree_const_iterator_17de_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_5f6e_ref(
    __x: __map_const_iterator_5f6e,
    __y: __map_const_iterator_5f6e,
) -> bool {
    op_eq___tree_const_iterator_c4c2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_fd7f_ref(
    __x: __map_const_iterator_fd7f,
    __y: __map_const_iterator_fd7f,
) -> bool {
    op_ne___tree_const_iterator_badc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_224d_ref(
    __x: __map_const_iterator_224d,
    __y: __map_const_iterator_224d,
) -> bool {
    op_ne___tree_const_iterator_da4d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_7e62_ref(
    __x: __map_const_iterator_7e62,
    __y: __map_const_iterator_7e62,
) -> bool {
    op_ne___tree_const_iterator_6732_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_d578_ref(
    __x: __map_const_iterator_d578,
    __y: __map_const_iterator_d578,
) -> bool {
    op_ne___tree_const_iterator_f0c6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_7125_ref(
    __x: __map_const_iterator_7125,
    __y: __map_const_iterator_7125,
) -> bool {
    op_ne___tree_const_iterator_17de_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_051a_ref(
    __x: __map_const_iterator_051a,
    __y: __map_const_iterator_051a,
) -> bool {
    op_ne___tree_const_iterator_9e97_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_543d_ref(
    __x: __map_const_iterator_543d,
    __y: __map_const_iterator_543d,
) -> bool {
    op_ne___tree_const_iterator_b957_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_CZString_Value {
    pub __tree_: __tree_5370,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_const_Instruction_ptr {
    pub __tree_: __tree_c771,
}

impl rt::Destroy for map_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_i32) { map_i32_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_string {
    pub __tree_: __tree_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_u32_less_i32_e5b8 {
    pub __tree_: __tree_d0de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_MoveOnlyType_i32 {
    pub __tree_: __tree_0a7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_MutablePage_ptr {
    pub __tree_: __tree_5374,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_Constant {
    pub __tree_: __tree_ec7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_Block_ptr {
    pub __tree_: __tree_7d21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_Value {
    pub __tree_: __tree_adff,
}

impl rt::Destroy for map_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_Value) { map_string_Value::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_unique_ptr_vector_i32 {
    pub __tree_: __tree_a712,
}

impl rt::Destroy for map_string_unique_ptr_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_unique_ptr_vector_i32) { map_string_unique_ptr_vector_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_unique_ptr_GcHistogram {
    pub __tree_: __tree_f332,
}

impl rt::Destroy for map_string_unique_ptr_GcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_unique_ptr_GcHistogram) { map_string_unique_ptr_GcHistogram::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_ExportSnapshot {
    pub __tree_: __tree_f6fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_Global_Module {
    pub __tree_: __tree_0e98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_CapturedOperation {
    pub __tree_: __tree_e42e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_CanonicalTypeIndex {
    pub __tree_: __tree_2456,
}

impl rt::Destroy for map_string_CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_CanonicalTypeIndex) { map_string_CanonicalTypeIndex::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_bool {
    pub __tree_: __tree_cd45,
}

impl rt::Destroy for map_usize_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_bool) { map_usize_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_MoveOnlyType_usize {
    pub __tree_: __tree_36c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_UseCounterFeature_i32 {
    pub __tree_: __tree_461a,
}

impl rt::Destroy for map_UseCounterFeature_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_UseCounterFeature_i32) { map_UseCounterFeature_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_MachineRepresentation_i32 {
    pub __tree_: __tree_5dee,
}

impl rt::Destroy for map_MachineRepresentation_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_MachineRepresentation_i32) { map_MachineRepresentation_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_5536 {
    pub __tree_: __tree_c869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_f970 {
    pub __tree_: __tree_8ae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_3020 {
    pub __tree_: __tree_eda1,
}

impl rt::Destroy for map_3020 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_3020) { map_3020::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Key_Key {
    pub __tree_: __tree_2a69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShuffleMap {
    pub __tree_: __tree_b22f,
}

impl rt::Destroy for ShuffleMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShuffleMap) { ShuffleMap::dtor(this) }
}

impl map_i32_const_Instruction_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c771::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_c712::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b927::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_ae81::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0a7e::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_b421::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5374::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_6246::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ec7b::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_a580::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_Block_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7d21::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_f508::new(rt::zeroed!(less_i32)));
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_adff::ctor___map_value_compare_string_f113_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_string_f113::new(rt::zeroed!(less_string)),
        );
    }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a712::ctor(&raw mut (*this).__tree_, __map_value_compare_string_fd27::new(rt::zeroed!(less_string)));
    }
}

impl map_string_unique_ptr_GcHistogram {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f332::ctor(&raw mut (*this).__tree_, __map_value_compare_string_f17d::new(rt::zeroed!(less_string)));
    }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f6fe::ctor(&raw mut (*this).__tree_, __map_value_compare_string_6397::new(rt::zeroed!(less_string)));
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0e98::ctor(&raw mut (*this).__tree_, __map_value_compare_string_3fd5::new(rt::zeroed!(less_string)));
    }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e42e::ctor(&raw mut (*this).__tree_, __map_value_compare_string_515c::new(rt::zeroed!(less_string)));
    }
}

impl map_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_2456::ctor(&raw mut (*this).__tree_, __map_value_compare_string_54a2::new(rt::zeroed!(less_string)));
    }
}

impl map_usize_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_cd45::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_60a3::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_36c3::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_9fd6::new(rt::zeroed!(less_usize)));
    }
}

impl map_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_461a::ctor(&raw mut (*this).__tree_, __map_value_compare_07af::new(rt::zeroed!(less_UseCounterFeature)));
    }
}

impl map_5536 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c869::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_64dd::new(rt::zeroed!(less_MachineRepresentation)),
        );
    }
}

impl map_f970 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_8ae9::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_1076::new(rt::zeroed!(less_MachineRepresentation)),
        );
    }
}

impl map_3020 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_eda1::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_7acf::new(rt::zeroed!(CompareOperandModuloType)),
        );
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_2a69::ctor___map_value_compare_Key_pair_const_Key_Key_less_Key_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_Key_pair_const_Key_Key_less_Key::new(rt::zeroed!(less_Key)),
        );
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_u32) {
        __tree_d0de::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_u32_less_i32::new(__comp),
            __a,
        );
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn ctor_map_Key_Key_ref(this: *mut Self, __m: *const Self) {
        __tree_2a69::ctor(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_map_i32_i32_ref_5fbeb(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_b4ae::__Cr_op_assign___tree_b4ae_ref_e50a7(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_6390::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_d0de::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_f4a3::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn ctor_map_i32_i32_ref(this: *mut Self, __m: *mut Self) {
        __tree_b4ae::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn ctor_map_string_Value_ref(this: *mut Self, __m: *mut Self) {
        __tree_adff::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_map_i32_i32_ref_62297(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_b4ae::__Cr_op_assign___tree_b4ae_ref_273eb(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_pair_const_i32_i32(
        this: *mut Self,
        __il: initializer_list_pair_const_i32_i32,
        __comp: less_i32,
    ) {
        __tree_b4ae::ctor___map_value_compare_i32_pair_const_i32_i32_less_i32_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_i32_less_i32::new(__comp),
        );
        Self::insert_const_pair_const_i32_i32_ptr(this, __il.begin(), __il.end());
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_51ba, __comp: less_MachineRepresentation) {
        __tree_5dee::ctor(&raw mut (*this).__tree_, __map_value_compare_031b::new(__comp));
        Self::insert_e7c6(this, __il.begin(), __il.end());
    }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_ae3b, __comp: less_ShuffleKey) {
        __tree_b22f::ctor(&raw mut (*this).__tree_, __map_value_compare_ShuffleKey_4be5::new(__comp));
        Self::insert_9a30(this, __il.begin(), __il.end());
    }
}

impl map_i32_const_Instruction_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c771::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b927::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0a7e::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5374::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ec7b::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_Block_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7d21::dtor(&raw mut (*this).__tree_); }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_adff::dtor(&raw mut (*this).__tree_); }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_a712::dtor(&raw mut (*this).__tree_); }
}

impl map_string_unique_ptr_GcHistogram {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f332::dtor(&raw mut (*this).__tree_); }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f6fe::dtor(&raw mut (*this).__tree_); }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0e98::dtor(&raw mut (*this).__tree_); }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e42e::dtor(&raw mut (*this).__tree_); }
}

impl map_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_2456::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_cd45::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_36c3::dtor(&raw mut (*this).__tree_); }
}

impl map_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_461a::dtor(&raw mut (*this).__tree_); }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5dee::dtor(&raw mut (*this).__tree_); }
}

impl map_5536 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c869::dtor(&raw mut (*this).__tree_); }
}

impl map_f970 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8ae9::dtor(&raw mut (*this).__tree_); }
}

impl map_3020 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_eda1::dtor(&raw mut (*this).__tree_); }
}

impl map_b801 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_22e9::dtor(&raw mut (*this).__tree_); }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_2a69::dtor(&raw mut (*this).__tree_); }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b22f::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_b4ae::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_72d2 {
        __map_iterator_72d2::new___tree_iterator_5447(__tree_0a7e::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_ae25 {
        __map_iterator_ae25::new(__tree_5374::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0d1f {
        __map_iterator_0d1f::new___tree_iterator_03f3(__tree_e42e::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_b74a {
        __map_iterator_b74a::new(__tree_f4a3::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_bool {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_25b9 {
        __map_iterator_25b9::new(__tree_cd45::begin(&raw mut (*this).__tree_))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_08e4 {
        __map_iterator_08e4::new(__tree_2a69::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_b4ae::begin_const(&raw const (*this).__tree_))
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_5f6e {
        __map_const_iterator_5f6e::new___tree_const_iterator_c4c2(__tree_d0de::begin(&raw const (*this).__tree_))
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_7e62 {
        __map_const_iterator_7e62::new___tree_const_iterator_6732(__tree_adff::begin_const(&raw const (*this).__tree_))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_543d {
        __map_const_iterator_543d::new(__tree_0e98::begin(&raw const (*this).__tree_))
    }
}

impl map_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_224d {
        __map_const_iterator_224d::new(__tree_2456::begin(&raw const (*this).__tree_))
    }
}

impl map_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_fd7f {
        __map_const_iterator_fd7f::new(__tree_461a::begin(&raw const (*this).__tree_))
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_d578 {
        __map_const_iterator_d578::new(__tree_5dee::begin(&raw const (*this).__tree_))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_7125 {
        __map_const_iterator_7125::new(__tree_2a69::begin_const(&raw const (*this).__tree_))
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_72d2 {
        __map_iterator_72d2::new___tree_iterator_5447(__tree_0a7e::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ae25 {
        __map_iterator_ae25::new(__tree_5374::end(&raw mut (*this).__tree_))
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_66a8 {
        __map_iterator_66a8::new(__tree_adff::end(&raw mut (*this).__tree_))
    }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c7a0 {
        __map_iterator_c7a0::new(__tree_a712::end(&raw mut (*this).__tree_))
    }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c48a {
        __map_iterator_c48a::new(__tree_f6fe::end(&raw mut (*this).__tree_))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_63d6 {
        __map_iterator_63d6::new(__tree_0e98::end(&raw mut (*this).__tree_))
    }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0d1f {
        __map_iterator_0d1f::new___tree_iterator_03f3(__tree_e42e::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_b74a {
        __map_iterator_b74a::new(__tree_f4a3::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_bool {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_25b9 {
        __map_iterator_25b9::new(__tree_cd45::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_b80f {
        __map_iterator_b80f::new___tree_iterator_ae44(__tree_36c3::end(&raw mut (*this).__tree_))
    }
}

impl map_5536 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_7356 {
        __map_iterator_7356::new(__tree_c869::end(&raw mut (*this).__tree_))
    }
}

impl map_f970 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_64c2 {
        __map_iterator_64c2::new(__tree_8ae9::end(&raw mut (*this).__tree_))
    }
}

impl map_3020 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f3a7 {
        __map_iterator_f3a7::new(__tree_eda1::end(&raw mut (*this).__tree_))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_08e4 {
        __map_iterator_08e4::new(__tree_2a69::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_b4ae::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_5f6e {
        __map_const_iterator_5f6e::new___tree_const_iterator_c4c2(__tree_d0de::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_0485 {
        __map_const_iterator_0485::new___tree_const_iterator_8b6e(__tree_ec7b::end(&raw const (*this).__tree_))
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7e62 {
        __map_const_iterator_7e62::new___tree_const_iterator_6732(__tree_adff::end_const(&raw const (*this).__tree_))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_543d {
        __map_const_iterator_543d::new(__tree_0e98::end_const(&raw const (*this).__tree_))
    }
}

impl map_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_224d {
        __map_const_iterator_224d::new(__tree_2456::end(&raw const (*this).__tree_))
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_051a {
        __map_const_iterator_051a::new(__tree_f4a3::end_const(&raw const (*this).__tree_))
    }
}

impl map_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_fd7f {
        __map_const_iterator_fd7f::new(__tree_461a::end(&raw const (*this).__tree_))
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_d578 {
        __map_const_iterator_d578::new(__tree_5dee::end_const(&raw const (*this).__tree_))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7125 {
        __map_const_iterator_7125::new(__tree_2a69::end_const(&raw const (*this).__tree_))
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator_d578 { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator_d578 { Self::end(this) }
}

impl map_i32_const_Instruction_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_c771::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_b4ae::size(&raw const (*this).__tree_) == 0 }
}

impl map_string_unique_ptr_GcHistogram {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_f332::size(&raw const (*this).__tree_) == 0 }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_0e98::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_36c3::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_b4ae::size(&raw const (*this).__tree_) }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_0a7e::size(&raw const (*this).__tree_) }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_adff::size(&raw const (*this).__tree_) }
}

impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_size_const_606c0(this: *const Self) -> usize {
        __tree_5310::__Cr_size_const_000ce(&raw const (*this).__tree_)
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_36c3::size(&raw const (*this).__tree_) }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_2a69::size(&raw const (*this).__tree_) }
}

impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f9a28(
        this: *const Self,
        __arg: *const [i8; 19],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_3b93b(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_5e04c(
        this: *const Self,
        __arg: *const [i8; 23],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_ce65c(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_2dcd4(
        this: *const Self,
        __arg: *const [i8; 3],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_820f8(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_f6c0f(
        this: *const Self,
        __arg: *const [i8; 4],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_7ba50(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_5c0f5(
        this: *const Self,
        __arg: *const [i8; 5],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_36985(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_a0d83(
        this: *const Self,
        __arg: *const [i8; 6],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_fca67(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_18b18(
        this: *const Self,
        __arg: *const [i8; 7],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_e9e3b(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_db492(
        this: *const Self,
        __arg: *const [i8; 8],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_a52a7(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_0_i8_array_ref_const_1162_91e10(
        this: *const Self,
        __arg: *const [i8; 9],
    ) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_i8_array_i8_array_ref_const_1437_d3323(&raw const (*this).__tree_, __arg);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn emplace_i32_ref_i32_ref(this: *mut Self, __args: *const i32, __args_2: *const i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_b4ae::__emplace_unique_i32_ref_i32_ref(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_i32(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_b4ae::__emplace_unique_i32_ref_i32(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_f80d0(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__Cr___emplace_unique_i32_ref_i32_ref_i32_ref_i32_ref_1076_e1dbf(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_u32_ref_i32_ref_u32_ref_1185_b3bc4(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const u32,
    ) -> pair_b2ed {
        pair_b2ed::new_5603(__tree_d0de::__Cr___emplace_unique_i32_ref_u32_ref_i32_ref_u32_ref_1076_fc2d6(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_u32_ref_i32_ref_u32_ref_1185_78b88(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
    ) -> pair_b2ed {
        pair_b2ed::new_5603(__tree_d0de::__Cr___emplace_unique_i32_ref_u32_ref_i32_ref_u32_ref_1076_ac8fe(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn emplace_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair_1a71 {
        pair_1a71::new_c6a8(__tree_f6fe::__emplace_unique_string_ref_ExportSnapshot(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn emplace_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Global_Module,
    ) -> pair_6dad {
        pair_6dad::new_0e9b(__tree_0e98::__emplace_unique_string_ref_Global_Module(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn emplace_fb9c(this: *mut Self, __args: *mut pair_const_usize_MoveOnlyType_usize) -> pair_391d {
        pair_391d::new_a6cf(__tree_36c3::__emplace_unique_e714(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType_usize,
    ) -> pair_391d {
        pair_391d::new_a6cf(__tree_36c3::__emplace_unique_usize_ref_MoveOnlyType_usize(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn emplace_MachineRepresentation_i32_ref(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> pair_2a92 {
        pair_2a92::new_5f71(__tree_5dee::__emplace_unique_MachineRepresentation_i32_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_5536 {
    #[inline]
    pub unsafe fn emplace_6371(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_AllocatedOperand,
    ) -> pair_5efc {
        pair_5efc::new_eb43(__tree_c869::__emplace_unique_4cf5(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_f970 {
    #[inline]
    pub unsafe fn emplace_9fc9(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_ConstantOperand,
    ) -> pair_7553 {
        pair_7553::new_c1ba(__tree_8ae9::__emplace_unique_61b6(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn insert_pair_i32_Constant_0(this: *mut Self, __p: *mut pair_i32_Constant) -> pair_21b3 {
        pair_21b3::new_de83(__tree_ec7b::__emplace_unique_pair_i32_Constant(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn insert_pair_string_Value_0(this: *mut Self, __p: *mut pair_string_Value) -> pair_9053 {
        pair_9053::new_e579(__tree_adff::__emplace_unique_pair_string_Value(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn insert_pair_string_CanonicalTypeIndex_0(
        this: *mut Self,
        __p: *mut pair_string_CanonicalTypeIndex,
    ) -> pair_edce {
        pair_edce::new_5495(__tree_2456::__emplace_unique_pair_string_CanonicalTypeIndex(&raw mut (*this).__tree_, __p))
    }
}

impl map_3020 {
    #[inline]
    pub unsafe fn insert_e142(this: *mut Self, __p: *mut pair_998d) -> pair_81b1 {
        pair_81b1::new_ab2c(__tree_eda1::__emplace_unique_963e(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn insert_pair_string_Value_0___map_const_iterator_7e62(
        this: *mut Self,
        __pos: __map_const_iterator_7e62,
        __p: *mut pair_string_Value,
    ) -> __map_iterator_66a8 {
        __map_iterator_66a8::new(
            __tree_adff::__emplace_hint_unique_pair_string_Value(&raw mut (*this).__tree_, __pos.__i_, __p).first,
        )
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_b4ae::__emplace_unique_pair_const_i32_i32(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_MoveOnlyType_i32) -> pair_4185 {
        pair_4185::new_f865(__tree_0a7e::__emplace_unique_pair_const_i32_MoveOnlyType_i32(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_i32_Block_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_Block_ptr) -> pair_8ffd {
        pair_8ffd::new_b970(__tree_7d21::__emplace_unique_pair_const_i32_Block_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_i32) -> pair_a98b {
        pair_a98b::new_fe4a(__tree_dd3b::__emplace_unique_pair_const_string_i32(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_CapturedOperation) -> pair_abeb {
        pair_abeb::new_1c14(__tree_e42e::__emplace_unique_b86e(&raw mut (*this).__tree_, __v))
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_usize_MoveOnlyType_usize) -> pair_391d {
        pair_391d::new_a6cf(__tree_36c3::__emplace_unique_e714(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn insert_const_pair_const_i32_i32_ptr(
        this: *mut Self,
        __first: *const pair_const_i32_i32,
        __last: *const pair_const_i32_i32,
    ) {
        __tree_b4ae::__insert_range_unique_fe8b(&raw mut (*this).__tree_, __first, __last);
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn insert_e7c6(
        this: *mut Self,
        __first: *const pair_const_MachineRepresentation_i32,
        __last: *const pair_const_MachineRepresentation_i32,
    ) {
        __tree_5dee::__insert_range_unique_3453(&raw mut (*this).__tree_, __first, __last);
    }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn insert_9a30(
        this: *mut Self,
        __first: *const pair_const_ShuffleKey_6bb4,
        __last: *const pair_const_ShuffleKey_6bb4,
    ) {
        __tree_b22f::__insert_range_unique_8460(&raw mut (*this).__tree_, __first, __last);
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn try_emplace_i32_ref(this: *mut Self, __k: *const i32, __args: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_b4ae::__emplace_unique_8a04(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_da72c(__args),
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_i32_ref_1251(this: *mut Self, __k: *mut i32, __args: *const i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_b4ae::__emplace_unique_1cb6(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__args),
        ))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_8192(this: *mut Self, __p: __map_iterator_8192) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_b4ae::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_5da7::new___tree_iterator_730f(__p.__i_),
        ))
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_72d2) -> __map_iterator_72d2 {
        __map_iterator_72d2::new___tree_iterator_5447(__tree_0a7e::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_f7b5::new(__p.__i_),
        ))
    }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_ae25) -> __map_iterator_ae25 {
        __map_iterator_ae25::new(__tree_5374::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b51b::new(__p.__i_),
        ))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn erase___map_iterator_08e4(this: *mut Self, __p: __map_iterator_08e4) -> __map_iterator_08e4 {
        __map_iterator_08e4::new(__tree_2a69::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_17de::new(__p.__i_),
        ))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_b4ae::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_6390::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_d0de::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const InterpreterState_Key) -> usize {
        __tree_2a69::__erase_unique_Key(&raw mut (*this).__tree_, __k)
    }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_a712::clear(&raw mut (*this).__tree_); }
}

impl map_string_unique_ptr_GcHistogram {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_f332::clear(&raw mut (*this).__tree_); }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_f6fe::clear(&raw mut (*this).__tree_); }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_0e98::clear(&raw mut (*this).__tree_); }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_b4ae::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_ae25 {
        __map_iterator_ae25::new(__tree_5374::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_Block_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_2351 {
        __map_iterator_2351::new___tree_iterator_00d9(__tree_7d21::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_c48a {
        __map_iterator_c48a::new(__tree_f6fe::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_63d6 {
        __map_iterator_63d6::new(__tree_0e98::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_b80f {
        __map_iterator_b80f::new___tree_iterator_ae44(__tree_36c3::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const MachineRepresentation) -> __map_iterator_80fc {
        __map_iterator_80fc::new(__tree_5dee::find_MachineRepresentation(&raw mut (*this).__tree_, __k))
    }
}

impl map_5536 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const MachineRepresentation) -> __map_iterator_7356 {
        __map_iterator_7356::new(__tree_c869::find_MachineRepresentation(&raw mut (*this).__tree_, __k))
    }
}

impl map_f970 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const MachineRepresentation) -> __map_iterator_64c2 {
        __map_iterator_64c2::new(__tree_8ae9::find_MachineRepresentation(&raw mut (*this).__tree_, __k))
    }
}

impl map_3020 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstructionOperand) -> __map_iterator_f3a7 {
        __map_iterator_f3a7::new(__tree_eda1::find_InstructionOperand(&raw mut (*this).__tree_, __k))
    }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const ShuffleKey) -> __map_iterator_6e6a {
        __map_iterator_6e6a::new(__tree_b22f::find_ShuffleKey(&raw mut (*this).__tree_, __k))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const *const AstRawString) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::find_const_AstRawString_ptr_const(&raw const (*this).__tree_, __k))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_6390::find_i32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_u32_less_i32_e5b8 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __map_const_iterator_5f6e {
        __map_const_iterator_5f6e::new___tree_const_iterator_c4c2(__tree_d0de::find_i32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __map_const_iterator_0485 {
        __map_const_iterator_0485::new___tree_const_iterator_8b6e(__tree_ec7b::find_i32(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_2d2f {
        __map_const_iterator_2d2f::new___tree_const_iterator_d3b5(__tree_e42e::find_string(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __map_const_iterator_051a {
        __map_const_iterator_051a::new(__tree_f4a3::find_u32(&raw const (*this).__tree_, __k))
    }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const InterpreterState_Key) -> __map_const_iterator_7125 {
        __map_const_iterator_7125::new(__tree_2a69::find_Key_const(&raw const (*this).__tree_, __k))
    }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(this: *mut Self, __k: *const *const i8) -> __map_iterator_c7a0 {
        __map_iterator_c7a0::new(__tree_a712::find_const_i8_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn find_i8_array_less_string_0(this: *mut Self, __k: *const [i8; 9]) -> __map_iterator_63d6 {
        __map_iterator_63d6::new(__tree_0e98::find_i8_array(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __tree_b4ae::__count_unique_i32(&raw const (*this).__tree_, __k)
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const string) -> usize {
        __tree_5310::__count_unique_string(&raw const (*this).__tree_, __k)
    }
}

impl map_i32_i32 {
    pub unsafe fn __Cr_op_index_i32_ref_5e3bc(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::op_arrow(
            &__tree_b4ae::__emplace_unique_1a62(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_string {
    pub unsafe fn __Cr_op_index_i32_ref_4b6b4(this: *mut Self, __k: *const i32) -> *mut string {
        &raw mut (*__tree_iterator_f4c3::op_arrow(
            &__tree_b927::__emplace_unique_d65e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_MoveOnlyType_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut MoveOnlyType_i32 {
        &raw mut (*__tree_iterator_5447::op_arrow(
            &__tree_0a7e::__emplace_unique_a656(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_MutablePage_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut MutablePage {
        &raw mut (*__tree_iterator_94fa::op_arrow(
            &__tree_5374::__emplace_unique_6ff2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_Block_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut Block {
        &raw mut (*__tree_iterator_00d9::op_arrow(
            &__tree_7d21::__emplace_unique_5c52(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_CapturedOperation {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut TestInstance_CapturedOperation {
        &raw mut (*__tree_iterator_03f3::op_arrow(
            &__tree_e42e::__emplace_unique_7945(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_bool {
    pub unsafe fn __Cr_op_index_usize_ref_a52ea(this: *mut Self, __k: *const usize) -> *mut bool {
        &raw mut (*__tree_iterator_5d76::op_arrow(
            &__tree_cd45::__emplace_unique_7b15(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_UseCounterFeature_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const Isolate_UseCounterFeature) -> *mut i32 {
        &raw mut (*__tree_iterator_dbbf::op_arrow(
            &__tree_461a::__emplace_unique_49ca(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_UseCounterFeature_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_5536 {
    pub unsafe fn op_index(this: *mut Self, __k: *const MachineRepresentation) -> *mut vector_AllocatedOperand {
        &raw mut (*__tree_iterator_b035::op_arrow(
            &__tree_c869::__emplace_unique_c107(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_MachineRepresentation_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_f970 {
    pub unsafe fn op_index(this: *mut Self, __k: *const MachineRepresentation) -> *mut vector_ConstantOperand {
        &raw mut (*__tree_iterator_35ef::op_arrow(
            &__tree_8ae9::__emplace_unique_e76a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_MachineRepresentation_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_string {
    pub unsafe fn __Cr_op_index_i32_ref_82633(this: *mut Self, __k: *mut i32) -> *mut string {
        &raw mut (*__tree_iterator_f4c3::op_arrow(
            &__tree_b927::__emplace_unique_0cba(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut i32 {
        &raw mut (*__tree_iterator_988f::op_arrow(
            &__tree_dd3b::__emplace_unique_2381(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_unique_ptr_vector_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut unique_ptr_vector_i32 {
        &raw mut (*__tree_iterator_5040::op_arrow(
            &__tree_a712::__emplace_unique_0b93(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_unique_ptr_GcHistogram {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut unique_ptr_GcHistogram {
        &raw mut (*__tree_iterator_a5d0::op_arrow(
            &__tree_f332::__emplace_unique_9422(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl JsonObject {
    pub unsafe fn __Cr_op_index_string_ref_47bde(this: *mut Self, __k: *mut string) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_ac8ec(
            &__tree_5310::__emplace_unique_e345(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl CompilationPriorities {
    pub unsafe fn op_index(this: *mut Self, __k: *mut u32) -> *mut CompilationPriority {
        &raw mut (*__tree_iterator_e863::op_arrow(
            &__tree_dc5d::__emplace_unique_fca6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_bool {
    pub unsafe fn __Cr_op_index_usize_ref_06b8a(this: *mut Self, __k: *mut usize) -> *mut bool {
        &raw mut (*__tree_iterator_5d76::op_arrow(
            &__tree_cd45::__emplace_unique_09e0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_usize(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Key_Key {
    pub unsafe fn op_index(this: *mut Self, __k: *mut InterpreterState_Key) -> *mut InterpreterState_Key {
        &raw mut (*__tree_iterator_42c5::op_arrow(
            &__tree_2a69::__emplace_unique_a716(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Key(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl ShuffleMap {
    pub unsafe fn op_index(this: *mut Self, __k: *mut ShuffleKey) -> *const array_i8_16 {
        &raw const (*__tree_iterator_33c5::op_arrow(
            &__tree_b22f::__emplace_unique_3ea4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_ShuffleKey(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_vector_pair_u32_u8 {
    pub unsafe fn at(this: *mut Self, __k: *const u32) -> *mut vector_pair_u32_u8 {
        let mut parts = __tree_6128::__find_equal_u32(&raw mut (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node_0184::__get_value(__static_fancy_pointer_cast_892b(*child))).second
    }
}

impl map_u32_8547 {
    pub unsafe fn at(this: *mut Self, __k: *const u32) -> *mut vector_pair_u32_CallTargetVector {
        let mut parts = __tree_d40f::__find_equal_u32(&raw mut (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node_9f1a::__get_value(__static_fancy_pointer_cast_5ab5(*child))).second
    }
}

impl map_40e3 {
    pub unsafe fn at(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> *const *const SourceTextModuleDescriptor_Entry {
        let mut parts = __tree_a9f2::__find_equal_const_AstRawString_ptr_const(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c9a1::__get_value(__static_fancy_pointer_cast_1a9a(*child))).second
    }
}

impl map_ff67 {
    pub unsafe fn at(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> *const pair_const_AstRawString_ptr_Location {
        let mut parts = __tree_6a1b::__find_equal_const_AstRawString_ptr_const(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_b6f5::__get_value(__static_fancy_pointer_cast_c791(*child))).second
    }
}

impl JsonObject {
    pub unsafe fn at(this: *const Self, __k: *const string) -> *const JsonValue {
        let mut parts =
            __tree_5310::__Cr___find_equal_string_string_ref_const_1437_58c66(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c7d7::__Cr___get_value_bec2b(__static_fancy_pointer_cast_7543(*child))).second
    }
}

#[inline]
pub unsafe fn op_eq_i32_i32_less_i32_721c(__x: *const map_i32_i32, __y: *const map_i32_i32) -> bool {
    map_i32_i32::size(__x) == map_i32_i32::size(__y)
        && equal_7254(map_i32_i32::begin_const(__x), map_i32_i32::end_const(__x), map_i32_i32::begin_const(__y))
}

#[inline]
pub unsafe fn op_eq_Key_Key_less_Key_cd27(__x: *const map_Key_Key, __y: *const map_Key_Key) -> bool {
    map_Key_Key::size(__x) == map_Key_Key::size(__y)
        && equal_ad48(map_Key_Key::begin_const(__x), map_Key_Key::end_const(__x), map_Key_Key::begin_const(__y))
}

#[inline]
pub unsafe fn erase_if_i32_i32_less_i32_1ecb(
    __c: *mut map_i32_i32,
    mut __pred: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_4_Lambda_212,
) -> usize {
    __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_bacb5(__c, &raw mut __pred)
}

#[inline]
pub unsafe fn erase_if_i32_i32_less_i32_692e(
    __c: *mut map_i32_i32,
    mut __pred: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_KnaMap_i32_i32_Lambda_212,
) -> usize {
    __Cr___libcpp_erase_if_container_map_i32_i32_Lambda_map_i32_i32_ref_Lambda_ref_26_55b7b(__c, &raw mut __pred)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_CrashKeyId_string {
    pub __tree_: __tree_ea3b,
}

impl rt::Destroy for multimap_CrashKeyId_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut multimap_CrashKeyId_string) { multimap_CrashKeyId_string::dtor(this) }
}

impl multimap_CrashKeyId_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ea3b::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_CrashKeyId_5619::new(rt::zeroed!(less_CrashKeyId)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ea3b::dtor(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_ea3b::size(&raw const (*this).__tree_) == 0 }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_CrashKeyId_string) -> __map_iterator_78b5 {
        __map_iterator_78b5::new(__tree_ea3b::__emplace_multi_pair_const_CrashKeyId_string(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_ea3b::clear(&raw mut (*this).__tree_); }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const AstRawString) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::find_const_AstRawString_ptr_const(&raw const (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const AstRawString) -> usize {
        __tree_b5e7::__count_multi_const_AstRawString_ptr(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn equal_range(this: *const Self, __k: *const *const AstRawString) -> pair_c1c7 {
        pair_c1c7::new_13c1(__tree_b5e7::__equal_range_multi_const_AstRawString_ptr(&raw const (*this).__tree_, __k))
    }
}
