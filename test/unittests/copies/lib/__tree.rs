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
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_persistent_handle::Global_Module;
use crate::lib::__functional::operations::{less_i32, less_string};
use crate::lib::__memory::allocator::allocator___tree_node_string_void_ptr;
use crate::lib::__memory::allocator_traits::allocator_traits_5304;
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__memory::unique_ptr::unique_ptr_23fa;
use crate::lib::__tree::{
    __tree_Region_ptr_aff2, __tree_balance_after_insert___tree_node_base_void_ptr_ptr,
    __tree_const_iterator_string_3d7e, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_string_d3f1,
    __tree_max___tree_node_base_void_ptr_ptr, __tree_min___tree_node_base_void_ptr_ptr, __tree_next_iter_70f5,
    __tree_node_base_void_ptr, __tree_node_destructor_ed72, __tree_node_string_void_ptr, __tree_prev_iter_dacf,
    __tree_remove___tree_node_base_void_ptr_ptr, __tree_string_f36e, __tree_string_f36e___tree_deleter,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_44d5, pair_552f};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple, tuple_usize_ref};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::address_region::AddressRegion;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_ef50;
use crate::src::builtins::copies::lib::__memory::allocator_traits::allocator_traits_4d06;
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0c50, __static_fancy_pointer_cast_1707, __static_fancy_pointer_cast_e9d6,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::unique_ptr_039c;
use crate::src::builtins::copies::lib::__tree::{
    __tree_dd3b, __tree_iterator_988f, __tree_node___value_type_string_i32_void_ptr, __tree_node_destructor_82ed,
};
use crate::src::builtins::copies::lib::__type_traits::make_transparent::__as_transparent_string_b2d2;
use crate::src::builtins::copies::lib::__utility::pair::pair_fbf1;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__functional::operations::{
    less_HeapObjectHeader_ptr, less_OpIndex, less_Tagged_Smi, less_f64, less_isize, less_u8, less_usize,
};
use crate::src::copies::lib::__memory::allocator::{
    allocator_0769, allocator_6c41, allocator___tree_node_Node_ptr_void_ptr, allocator___tree_node_i32_void_ptr,
    allocator___tree_node_u32_void_ptr, allocator___tree_node_usize_void_ptr, allocator___tree_node_void_ptr_void_ptr,
    allocator_dba3,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_0544, allocator_traits_2277, allocator_traits_623f, allocator_traits_78ff, allocator_traits_7d7f,
    allocator_traits_8989, allocator_traits_d040, allocator_traits_d942, allocator_traits_f64e,
};
use crate::src::copies::lib::__memory::construct_at::{__construct_at_8fdd, __construct_at_c7ec};
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0550, __static_fancy_pointer_cast_05ac, __static_fancy_pointer_cast_111f,
    __static_fancy_pointer_cast_1f9d, __static_fancy_pointer_cast_26c9, __static_fancy_pointer_cast_2d61,
    __static_fancy_pointer_cast_34f4, __static_fancy_pointer_cast_35a2, __static_fancy_pointer_cast_3c5f,
    __static_fancy_pointer_cast_3cfd, __static_fancy_pointer_cast_3ee7, __static_fancy_pointer_cast_3ff5,
    __static_fancy_pointer_cast_4428,
    __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref,
    __static_fancy_pointer_cast_597a, __static_fancy_pointer_cast_5da7, __static_fancy_pointer_cast_69e8,
    __static_fancy_pointer_cast_6ef7, __static_fancy_pointer_cast_719b, __static_fancy_pointer_cast_719d,
    __static_fancy_pointer_cast_7c04, __static_fancy_pointer_cast_7c49, __static_fancy_pointer_cast_89db,
    __static_fancy_pointer_cast_908c, __static_fancy_pointer_cast_93c2, __static_fancy_pointer_cast_9485,
    __static_fancy_pointer_cast_a198, __static_fancy_pointer_cast_a8da, __static_fancy_pointer_cast_b963,
    __static_fancy_pointer_cast_c4a7, __static_fancy_pointer_cast_c94d, __static_fancy_pointer_cast_d668,
    __static_fancy_pointer_cast_d8f7, __static_fancy_pointer_cast_ed88, __static_fancy_pointer_cast_f026,
    __static_fancy_pointer_cast_f07b, __static_fancy_pointer_cast_f246, __static_fancy_pointer_cast_f4e0,
    __static_fancy_pointer_cast_f5c5, pointer_traits_pair_const_string_i32_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_1328, unique_ptr_242f, unique_ptr_7285, unique_ptr_7f6c, unique_ptr_8cd4, unique_ptr_8cde,
    unique_ptr_a777, unique_ptr_cba8, unique_ptr_dc55, unique_ptr_ebe8,
};
use crate::src::copies::lib::__tree::{
    __tree_22e9, __tree_6390, __tree_6390___tree_deleter, __tree_6a1b, __tree_6cd1, __tree_AddressRegion_e6d1,
    __tree_Node_ptr_7bf9, __tree_a9f2, __tree_b4ae, __tree_b4ae___tree_deleter, __tree_b5e7,
    __tree_const_iterator_5da7, __tree_const_iterator_Node_ptr_cf3d, __tree_const_iterator_OpIndex_202a,
    __tree_const_iterator_ff28, __tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501, __tree_d3a8,
    __tree_dc5d, __tree_f4a3, __tree_f4a3___tree_deleter, __tree_i32_less_i32_ZoneIntAllocator,
    __tree_i32_less_i32_allocator_i32, __tree_i32_less_i32_allocator_i32___tree_deleter, __tree_iterator_0c80,
    __tree_iterator_730f, __tree_iterator_9011, __tree_iterator_Node_ptr_1473, __tree_iterator_OpIndex_7dd7,
    __tree_iterator_e863, __tree_iterator_i32_4dcd, __tree_iterator_u32_7c70, __tree_iterator_usize_c8e3,
    __tree_iterator_void_ptr_6bf1, __tree_node_AddressRegion_void_ptr, __tree_node_HeapObjectHeader_ptr_void_ptr,
    __tree_node_InstructionOperand_void_ptr, __tree_node_OpIndex_void_ptr, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_u32_i32_void_ptr, __tree_node_a337, __tree_node_destructor_1c77,
    __tree_node_destructor_3145, __tree_node_destructor_7eb3, __tree_node_destructor_8489, __tree_node_destructor_ae8b,
    __tree_node_destructor_b092, __tree_node_destructor_ce4f, __tree_node_destructor_d081, __tree_node_destructor_da23,
    __tree_node_fa79, __tree_node_i32_void_ptr, __tree_node_u32_void_ptr, __tree_node_usize_void_ptr,
    __tree_node_void_ptr_void_ptr, __tree_u32_less_u32_allocator_u32, __tree_usize_less_usize_allocator_usize,
    __tree_void_ptr_60f7, op_eq___tree_const_iterator_i32_50d3_ref, op_eq___tree_const_iterator_string_3d7e_ref,
    op_eq___tree_iterator_730f_ref, op_ne___tree_const_iterator_string_3d7e_ref,
};
use crate::src::copies::lib::__type_traits::make_transparent::{
    __as_transparent_OpIndex_less_OpIndex_0, __as_transparent_i32_less_i32_0, __as_transparent_usize_less_usize_0,
};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_0f8b, __lazy_compare_result_less_OpIndex_OpIndex,
    __lazy_compare_result_less_Tagged_Smi_Tagged_Smi, __lazy_synth_three_way_comparator_less_OpIndex_OpIndex,
    __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi, __lazy_synth_three_way_comparator_less_f64_f64,
    __lazy_synth_three_way_comparator_less_i32_i32, __lazy_synth_three_way_comparator_less_i32_i32_i32,
    __lazy_synth_three_way_comparator_less_isize_isize, __lazy_synth_three_way_comparator_less_u8_u8,
    __lazy_synth_three_way_comparator_less_usize_usize,
};
use crate::src::copies::lib::__utility::pair::{
    pair_3a48, pair_5285, pair_7414, pair_9877, pair_c44d, pair_c924, pair_const_i32_Constant, pair_const_i32_i32,
    pair_const_string_i32, pair_const_u32_CompilationPriority, pair_const_u32_i32, pair_d6ca, pair_de53,
};
use crate::src::copies::lib::map::{
    __lazy_synth_three_way_comparator_79e4, __lazy_synth_three_way_comparator_8186, __map_value_compare_c6e9,
    __map_value_compare_i32_pair_const_i32_i32_less_i32, __map_value_compare_u32_pair_const_u32_i32_less_u32,
};
use crate::src::copies::lib::tuple::{
    __Cr_tuple_i32_ref_2c637, __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_e6c8d,
    __Cr_tuple_usize_ref_70780,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::torque::copies::lib::__memory::allocator::allocator_4e6e;
use crate::src::torque::copies::lib::__memory::allocator_traits::allocator_traits_04c6;
use crate::src::torque::copies::lib::__memory::pointer_traits::pointer_traits_pair_const_string_JsonValue_ptr;
use crate::src::torque::copies::lib::__memory::unique_ptr::unique_ptr_cd7f;
use crate::src::torque::copies::lib::__tree::{
    __tree_5310, __tree_iterator_1821, __tree_node_c7d7, __tree_node_destructor_3916,
};
use crate::src::torque::copies::lib::__utility::pair::{pair_2a40, pair_const_string_JsonValue};
use crate::src::torque::copies::lib::map::{
    __lazy_synth_three_way_comparator_17bf, __lazy_synth_three_way_comparator_225d,
    __lazy_synth_three_way_comparator_6551, __lazy_synth_three_way_comparator_6ea1,
    __lazy_synth_three_way_comparator_a800, __map_value_compare_string_ece2,
};
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_i32, ZoneAllocator_5546, ZoneAllocator___tree_node_i32_void_ptr, ZoneAllocator_ddaf,
    ZoneIntAllocator,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_2568, __static_fancy_pointer_cast_9f04, __static_fancy_pointer_cast_e28d,
};
use crate::test_::common::copies::lib::__tree::{
    __tree_const_iterator_c4c2, __tree_iterator_8063, __tree_node___value_type_i32_u32_void_ptr,
};
use crate::test_::common::copies::lib::__type_traits::make_transparent::__as_transparent_i32_5aac;
use crate::test_::common::copies::lib::__utility::pair::{pair_00ad, pair_const_i32_u32};
use crate::test_::common::copies::lib::map::{
    __lazy_synth_three_way_comparator_cedc, __map_value_compare_i32_pair_const_i32_u32_less_i32,
};
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType_usize;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::include::v8_internal::StrongRootAllocator___tree_node_usize_void_ptr;
use crate::test_::unittests::copies::lib::__functional::operations::{
    less_BasePage_ptr, less_Node_ptr, less_NormalPage_ptr, less_const_CopyAssignable_ptr,
    less_const_MoveAssignable_ptr, less_const_NotAssignable_ptr, less_f32, less_i16, less_i64, less_i8, less_u16,
    less_u64,
};
use crate::test_::unittests::copies::lib::__iterator::distance::{distance_0753, distance_b74a};
use crate::test_::unittests::copies::lib::__iterator::next::{next_95fa, next_f5e4};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_PositionTableEntry_ptr, op_eq___wrap_iter_const_PositionTableEntry_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_0d14, allocator_0e19, allocator_0e9e, allocator_154b, allocator_176d, allocator_1c61, allocator_2c6d,
    allocator_36cd, allocator_3e41, allocator_570f, allocator_5891, allocator_6e99, allocator_7a9c, allocator_8295,
    allocator_8435, allocator_856a, allocator_87bb, allocator_88eb, allocator_910e, allocator_94d0,
    allocator___tree_node_OpIndex_void_ptr, allocator___tree_node_RuneRange_void_ptr,
    allocator___tree_node_Tagged_Smi_void_ptr, allocator___tree_node_f32_void_ptr, allocator___tree_node_f64_void_ptr,
    allocator___tree_node_i16_void_ptr, allocator___tree_node_i64_void_ptr, allocator___tree_node_i8_void_ptr,
    allocator___tree_node_isize_void_ptr, allocator___tree_node_u16_void_ptr, allocator___tree_node_u64_void_ptr,
    allocator___tree_node_u8_void_ptr, allocator_a093, allocator_b59d, allocator_b7cd, allocator_c204, allocator_c820,
    allocator_d23a, allocator_e324, allocator_e7c9, allocator_ef4a, allocator_f882,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_087d, allocator_traits_0a22, allocator_traits_1842, allocator_traits_1ab6, allocator_traits_1b3c,
    allocator_traits_20f0, allocator_traits_21a6, allocator_traits_25f8, allocator_traits_289a, allocator_traits_2c66,
    allocator_traits_2da6, allocator_traits_2ebf, allocator_traits_382c, allocator_traits_3ac8, allocator_traits_3b62,
    allocator_traits_41ab, allocator_traits_4237, allocator_traits_431e, allocator_traits_43be, allocator_traits_4776,
    allocator_traits_4bd9, allocator_traits_4f89, allocator_traits_55f2, allocator_traits_5ee9, allocator_traits_60d7,
    allocator_traits_69af, allocator_traits_7139, allocator_traits_72bf, allocator_traits_7925, allocator_traits_87e7,
    allocator_traits_9089, allocator_traits_92f1, allocator_traits_9a8d, allocator_traits_9b20, allocator_traits_a763,
    allocator_traits_b004, allocator_traits_b033, allocator_traits_d12e, allocator_traits_d581, allocator_traits_d9f6,
    allocator_traits_dd06, allocator_traits_e333, allocator_traits_e4ce, allocator_traits_eeed, allocator_traits_f046,
    allocator_traits_f050,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_03ac, __construct_at_0604, __construct_at_060e, __construct_at_0856, __construct_at_08b4,
    __construct_at_0a61, __construct_at_0ede, __construct_at_1312, __construct_at_138e, __construct_at_163c,
    __construct_at_1aea, __construct_at_1b22, __construct_at_1d77, __construct_at_1e3a, __construct_at_1ef9,
    __construct_at_20cb, __construct_at_2307, __construct_at_23ad, __construct_at_29f4, __construct_at_2a0a,
    __construct_at_2efe, __construct_at_38f5, __construct_at_3a7a, __construct_at_444e, __construct_at_465f,
    __construct_at_4a00, __construct_at_4a4c, __construct_at_4d0c, __construct_at_4dc8, __construct_at_4fe7,
    __construct_at_5164, __construct_at_51ba, __construct_at_531a, __construct_at_5990, __construct_at_5d4a,
    __construct_at_6614, __construct_at_67d7, __construct_at_6832, __construct_at_686d, __construct_at_6a60,
    __construct_at_6b44, __construct_at_6e01, __construct_at_7d49, __construct_at_8116, __construct_at_8146,
    __construct_at_831c, __construct_at_83c5, __construct_at_8444, __construct_at_85bc, __construct_at_8727,
    __construct_at_8932, __construct_at_8c61, __construct_at_8ce5, __construct_at_9216, __construct_at_9246,
    __construct_at_9567, __construct_at_99bd, __construct_at_9d67, __construct_at_9e9c, __construct_at_9ef4,
    __construct_at_a186, __construct_at_a824, __construct_at_aa4f, __construct_at_ab80, __construct_at_b71a,
    __construct_at_b739, __construct_at_b95d, __construct_at_bb4d, __construct_at_bb88, __construct_at_c39e,
    __construct_at_c3b4, __construct_at_d2f8, __construct_at_d69c, __construct_at_d731, __construct_at_dd06,
    __construct_at_e6b8, __construct_at_e8f2, __construct_at_fabc, __construct_at_fd21,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0154, __static_fancy_pointer_cast_060b, __static_fancy_pointer_cast_0674,
    __static_fancy_pointer_cast_07d2, __static_fancy_pointer_cast_0fe2, __static_fancy_pointer_cast_1189,
    __static_fancy_pointer_cast_14e9, __static_fancy_pointer_cast_175c, __static_fancy_pointer_cast_1869,
    __static_fancy_pointer_cast_18a9, __static_fancy_pointer_cast_1a3b, __static_fancy_pointer_cast_1b34,
    __static_fancy_pointer_cast_1b63, __static_fancy_pointer_cast_1cdb, __static_fancy_pointer_cast_1cf9,
    __static_fancy_pointer_cast_1e67, __static_fancy_pointer_cast_21be, __static_fancy_pointer_cast_222d,
    __static_fancy_pointer_cast_2363, __static_fancy_pointer_cast_2a18, __static_fancy_pointer_cast_2de3,
    __static_fancy_pointer_cast_2f0b, __static_fancy_pointer_cast_3116, __static_fancy_pointer_cast_3145,
    __static_fancy_pointer_cast_319b, __static_fancy_pointer_cast_33b7, __static_fancy_pointer_cast_3483,
    __static_fancy_pointer_cast_3617, __static_fancy_pointer_cast_3672, __static_fancy_pointer_cast_368a,
    __static_fancy_pointer_cast_39e2, __static_fancy_pointer_cast_3aad, __static_fancy_pointer_cast_3e70,
    __static_fancy_pointer_cast_3fb7, __static_fancy_pointer_cast_44fe, __static_fancy_pointer_cast_45f4,
    __static_fancy_pointer_cast_4698, __static_fancy_pointer_cast_4792, __static_fancy_pointer_cast_48d2,
    __static_fancy_pointer_cast_4a6c, __static_fancy_pointer_cast_4c2b, __static_fancy_pointer_cast_4dc5,
    __static_fancy_pointer_cast_50f8, __static_fancy_pointer_cast_5101, __static_fancy_pointer_cast_510d,
    __static_fancy_pointer_cast_5157, __static_fancy_pointer_cast_51bb, __static_fancy_pointer_cast_51f3,
    __static_fancy_pointer_cast_532d, __static_fancy_pointer_cast_5437, __static_fancy_pointer_cast_5508,
    __static_fancy_pointer_cast_5511, __static_fancy_pointer_cast_564c, __static_fancy_pointer_cast_592d,
    __static_fancy_pointer_cast_5c1a, __static_fancy_pointer_cast_5d2d, __static_fancy_pointer_cast_5d6a,
    __static_fancy_pointer_cast_606d, __static_fancy_pointer_cast_62c3, __static_fancy_pointer_cast_64d8,
    __static_fancy_pointer_cast_6650, __static_fancy_pointer_cast_6a17, __static_fancy_pointer_cast_6a3d,
    __static_fancy_pointer_cast_6b28, __static_fancy_pointer_cast_6b4c, __static_fancy_pointer_cast_6fac,
    __static_fancy_pointer_cast_7239, __static_fancy_pointer_cast_7543, __static_fancy_pointer_cast_7557,
    __static_fancy_pointer_cast_7a71, __static_fancy_pointer_cast_7b99, __static_fancy_pointer_cast_7cdd,
    __static_fancy_pointer_cast_7d4c, __static_fancy_pointer_cast_8088, __static_fancy_pointer_cast_8162,
    __static_fancy_pointer_cast_817c, __static_fancy_pointer_cast_8224, __static_fancy_pointer_cast_8288,
    __static_fancy_pointer_cast_8451, __static_fancy_pointer_cast_8508, __static_fancy_pointer_cast_87d9,
    __static_fancy_pointer_cast_87dd, __static_fancy_pointer_cast_8893, __static_fancy_pointer_cast_88f8,
    __static_fancy_pointer_cast_8b2d, __static_fancy_pointer_cast_8b3f, __static_fancy_pointer_cast_8b71,
    __static_fancy_pointer_cast_8c2e, __static_fancy_pointer_cast_8cba, __static_fancy_pointer_cast_8cd1,
    __static_fancy_pointer_cast_8d9f, __static_fancy_pointer_cast_8e5e, __static_fancy_pointer_cast_8fe1,
    __static_fancy_pointer_cast_9060, __static_fancy_pointer_cast_9205, __static_fancy_pointer_cast_9403,
    __static_fancy_pointer_cast_95c9, __static_fancy_pointer_cast_99a3, __static_fancy_pointer_cast_9eb7,
    __static_fancy_pointer_cast_9ed6, __static_fancy_pointer_cast_a003, __static_fancy_pointer_cast_a177,
    __static_fancy_pointer_cast_a1c0, __static_fancy_pointer_cast_a299, __static_fancy_pointer_cast_a2ad,
    __static_fancy_pointer_cast_a3eb, __static_fancy_pointer_cast_a569, __static_fancy_pointer_cast_a71e,
    __static_fancy_pointer_cast_a8b4, __static_fancy_pointer_cast_aa16, __static_fancy_pointer_cast_ad2d,
    __static_fancy_pointer_cast_adce, __static_fancy_pointer_cast_b288, __static_fancy_pointer_cast_b3ac,
    __static_fancy_pointer_cast_b438, __static_fancy_pointer_cast_b516, __static_fancy_pointer_cast_b5ab,
    __static_fancy_pointer_cast_b85f, __static_fancy_pointer_cast_b911, __static_fancy_pointer_cast_b91f,
    __static_fancy_pointer_cast_ba79, __static_fancy_pointer_cast_bc0f, __static_fancy_pointer_cast_bed0,
    __static_fancy_pointer_cast_c03d, __static_fancy_pointer_cast_c427, __static_fancy_pointer_cast_c490,
    __static_fancy_pointer_cast_c4df, __static_fancy_pointer_cast_c4e2, __static_fancy_pointer_cast_c5dd,
    __static_fancy_pointer_cast_c65e, __static_fancy_pointer_cast_c6fd, __static_fancy_pointer_cast_c72a,
    __static_fancy_pointer_cast_c78f, __static_fancy_pointer_cast_cc31, __static_fancy_pointer_cast_cd30,
    __static_fancy_pointer_cast_cde5, __static_fancy_pointer_cast_ce3b, __static_fancy_pointer_cast_ce96,
    __static_fancy_pointer_cast_d166, __static_fancy_pointer_cast_d28b, __static_fancy_pointer_cast_d407,
    __static_fancy_pointer_cast_d6e7, __static_fancy_pointer_cast_d6f7, __static_fancy_pointer_cast_d797,
    __static_fancy_pointer_cast_d87a, __static_fancy_pointer_cast_d8c7, __static_fancy_pointer_cast_d984,
    __static_fancy_pointer_cast_da52, __static_fancy_pointer_cast_dc59, __static_fancy_pointer_cast_dd1a,
    __static_fancy_pointer_cast_e205, __static_fancy_pointer_cast_e489, __static_fancy_pointer_cast_e4f6,
    __static_fancy_pointer_cast_ea9e, __static_fancy_pointer_cast_ee0a, __static_fancy_pointer_cast_ee33,
    __static_fancy_pointer_cast_f300, __static_fancy_pointer_cast_f336, __static_fancy_pointer_cast_f400,
    __static_fancy_pointer_cast_f65b, __static_fancy_pointer_cast_f6ba, __static_fancy_pointer_cast_f7f3,
    __static_fancy_pointer_cast_f7fc, __static_fancy_pointer_cast_f973, __static_fancy_pointer_cast_f9f8,
    pointer_traits_13d8, pointer_traits_223c, pointer_traits_74c6, pointer_traits_96b0, pointer_traits_993d,
    pointer_traits_const_RuneRange_ptr, pointer_traits_de55, pointer_traits_e316, pointer_traits_e57b,
    pointer_traits_e6a3, pointer_traits_f17e, pointer_traits_pair_const_Key_Key_ptr,
    pointer_traits_pair_const_i32_Block_ptr_ptr, pointer_traits_pair_const_i32_string_ptr,
    pointer_traits_pair_const_usize_bool_ptr,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_03ba_603ba, __Cr_unique_ptr_6153_26153, __Cr_unique_ptr_cc60_ccc60, __Cr_unique_ptr_db01_cdb01,
    unique_ptr_01a6, unique_ptr_0361, unique_ptr_0702, unique_ptr_0901, unique_ptr_16b0, unique_ptr_199f,
    unique_ptr_1a09, unique_ptr_220b, unique_ptr_2ea0, unique_ptr_34e0, unique_ptr_3676, unique_ptr_3ef1,
    unique_ptr_3fa0, unique_ptr_4190, unique_ptr_42a6, unique_ptr_462c, unique_ptr_5028, unique_ptr_5aa9,
    unique_ptr_63f3, unique_ptr_6c22, unique_ptr_6edf, unique_ptr_730a, unique_ptr_7aab, unique_ptr_93b7,
    unique_ptr_983b, unique_ptr_985a, unique_ptr_9a34, unique_ptr_a332, unique_ptr_a692, unique_ptr_a860,
    unique_ptr_c5d8, unique_ptr_c849, unique_ptr_cbb3, unique_ptr_cbc0, unique_ptr_cde2, unique_ptr_d00f,
    unique_ptr_d316, unique_ptr_d67b, unique_ptr_d9ef, unique_ptr_da7d, unique_ptr_ec4c, unique_ptr_eef6,
    unique_ptr_f048, unique_ptr_f2a4, unique_ptr_f47b, unique_ptr_f771, unique_ptr_f80f, unique_ptr_f89a,
};
use crate::test_::unittests::copies::lib::__type_traits::make_transparent::{
    __as_transparent_0133, __as_transparent_13b0, __as_transparent_2e59, __as_transparent_335a, __as_transparent_5d57,
    __as_transparent_65cf, __as_transparent_799c, __as_transparent_BasePage_ptr_less_BasePage_ptr_0,
    __as_transparent_Key_b5a3, __as_transparent_Node_ptr_less_Node_ptr_0, __as_transparent_NormalPage_ptr_bd2d,
    __as_transparent_RuneRange_RuneRangeLess_0, __as_transparent_ShuffleKey_aff0,
    __as_transparent_Tagged_Smi_less_Tagged_Smi_0, __as_transparent_c22e, __as_transparent_e924,
    __as_transparent_f32_less_f32_0, __as_transparent_f64_less_f64_0, __as_transparent_f990,
    __as_transparent_i16_less_i16_0, __as_transparent_i32_2623, __as_transparent_i32_2ed3, __as_transparent_i32_3ba7,
    __as_transparent_i32_502a, __as_transparent_i32_ac92, __as_transparent_i64_less_i64_0,
    __as_transparent_i8_less_i8_0, __as_transparent_isize_less_isize_0, __as_transparent_string_1cf4,
    __as_transparent_string_8cd9, __as_transparent_string_8d4a, __as_transparent_string_LengthThenLex_0,
    __as_transparent_string_b2a3, __as_transparent_string_c269, __as_transparent_string_e249,
    __as_transparent_string_eafb, __as_transparent_string_ed42, __as_transparent_u16_less_u16_0,
    __as_transparent_u64_less_u64_0, __as_transparent_u8_less_u8_0, __as_transparent_usize_1b90,
    __as_transparent_usize_35c9,
};
use crate::test_::unittests::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce,
    __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47,
    __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d,
    __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f, __lazy_compare_result_1dce,
    __lazy_compare_result_2779, __lazy_compare_result_LengthThenLex_string_string,
    __lazy_compare_result_RuneRangeLess_df6c, __lazy_compare_result_ea45, __lazy_compare_result_less_0e11,
    __lazy_compare_result_less_43ee, __lazy_compare_result_less_5673, __lazy_compare_result_less_7ab0,
    __lazy_compare_result_less_8df6, __lazy_compare_result_less_BasePage_ptr_BasePage_ptr,
    __lazy_compare_result_less_Key_Key, __lazy_compare_result_less_Node_ptr_Node_ptr,
    __lazy_compare_result_less_ShuffleKey_ShuffleKey, __lazy_compare_result_less_bcaf,
    __lazy_synth_three_way_comparator_746d, __lazy_synth_three_way_comparator_LengthThenLex_string_string,
    __lazy_synth_three_way_comparator_RuneRangeLess_775d, __lazy_synth_three_way_comparator_a594,
    __lazy_synth_three_way_comparator_affc, __lazy_synth_three_way_comparator_less_14c9,
    __lazy_synth_three_way_comparator_less_62b7, __lazy_synth_three_way_comparator_less_7ec4,
    __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr,
    __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr, __lazy_synth_three_way_comparator_less_f32_f32,
    __lazy_synth_three_way_comparator_less_fa59, __lazy_synth_three_way_comparator_less_i16_i16,
    __lazy_synth_three_way_comparator_less_i64_i64, __lazy_synth_three_way_comparator_less_i8_i8,
    __lazy_synth_three_way_comparator_less_u16_u16, __lazy_synth_three_way_comparator_less_u64_u64,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0841, pair_120e, pair_17d8, pair_1af8, pair_1b60, pair_1d2b, pair_20da, pair_2ca4, pair_35f9, pair_362a,
    pair_39a9, pair_4589, pair_4865, pair_4d57, pair_562a, pair_5888, pair_58df, pair_64f5, pair_693d, pair_6bc6,
    pair_715f, pair_7248, pair_7709, pair_83a4, pair_8b38, pair_8e9a, pair_91cd, pair_998d, pair_9a0b, pair_9dbd,
    pair_ad1f, pair_adc8, pair_bae7, pair_c9ff, pair_const_CrashKeyId_string, pair_const_Key_Key,
    pair_const_MachineRepresentation_i32, pair_const_ShuffleKey_6bb4, pair_const_UseCounterFeature_i32,
    pair_const_i32_Block_ptr, pair_const_i32_MoveOnlyType_i32, pair_const_i32_MutablePage_ptr,
    pair_const_i32_const_Instruction_ptr, pair_const_i32_string, pair_const_string_5cdf, pair_const_string_9b1d,
    pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation, pair_const_string_ExportSnapshot,
    pair_const_string_Global_Module, pair_const_string_Value, pair_const_usize_MoveOnlyType_usize,
    pair_const_usize_bool, pair_d25f, pair_d47a, pair_d4c4, pair_d6c9, pair_d9e5, pair_e23f, pair_e928, pair_eff8,
    pair_fc8c, pair_i32_Constant, pair_string_CanonicalTypeIndex, pair_string_Value,
};
use crate::test_::unittests::copies::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587,
    __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_72756,
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528,
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab, __try_key_extraction_069b,
    __try_key_extraction_2978, __try_key_extraction_311d, __try_key_extraction_523d, __try_key_extraction_6f8d,
    __try_key_extraction_9780, __try_key_extraction_AddressRegion_7330, __try_key_extraction_BasePage_ptr_f04a,
    __try_key_extraction_Key_Lambda_83ab, __try_key_extraction_Node_ptr_Lambda_a1c0,
    __try_key_extraction_NormalPage_ptr_fa6c, __try_key_extraction_OpIndex_Lambda_d9f6,
    __try_key_extraction_OpIndex_Lambda_dd39, __try_key_extraction_RuneRange_Lambda_2355,
    __try_key_extraction_RuneRange_Lambda_af6b, __try_key_extraction_ShuffleKey_4a5a,
    __try_key_extraction_ShuffleKey_b242, __try_key_extraction_Tagged_Smi_afeb, __try_key_extraction_a466,
    __try_key_extraction_a97a, __try_key_extraction_a9a6, __try_key_extraction_abd0, __try_key_extraction_ae7d,
    __try_key_extraction_bb3d, __try_key_extraction_ce69, __try_key_extraction_f32_Lambda_Lambda_f32_ref,
    __try_key_extraction_f64_Lambda_Lambda_f64_ref, __try_key_extraction_i16_Lambda_Lambda_i16_ref,
    __try_key_extraction_i32_Lambda_0905, __try_key_extraction_i32_Lambda_0fb2, __try_key_extraction_i32_Lambda_1467,
    __try_key_extraction_i32_Lambda_1767, __try_key_extraction_i32_Lambda_2e2f, __try_key_extraction_i32_Lambda_331e,
    __try_key_extraction_i32_Lambda_3a27, __try_key_extraction_i32_Lambda_52fc, __try_key_extraction_i32_Lambda_71a1,
    __try_key_extraction_i32_Lambda_817a, __try_key_extraction_i32_Lambda_8e8d, __try_key_extraction_i32_Lambda_99a6,
    __try_key_extraction_i32_Lambda_Lambda_i32_ref_i32, __try_key_extraction_i32_Lambda_c6de,
    __try_key_extraction_i32_Lambda_c772, __try_key_extraction_i32_Lambda_df0a, __try_key_extraction_i32_Lambda_e7c4,
    __try_key_extraction_i32_Lambda_eb12, __try_key_extraction_i64_Lambda_Lambda_i64_ref,
    __try_key_extraction_i8_Lambda_Lambda_i8_ref, __try_key_extraction_isize_Lambda_Lambda_isize,
    __try_key_extraction_isize_Lambda_Lambda_isize_ref, __try_key_extraction_string_Lambda_1745,
    __try_key_extraction_string_Lambda_2160, __try_key_extraction_string_Lambda_4423,
    __try_key_extraction_string_Lambda_697c, __try_key_extraction_string_Lambda_8728,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_string_Lambda_Lambda_string_ref,
    __try_key_extraction_string_Lambda_c114, __try_key_extraction_string_Lambda_c816,
    __try_key_extraction_string_Lambda_c857, __try_key_extraction_string_Lambda_d307,
    __try_key_extraction_string_Lambda_dbf5, __try_key_extraction_string_Lambda_e0cd,
    __try_key_extraction_string_Lambda_ecb6, __try_key_extraction_u16_Lambda_Lambda_u16_ref,
    __try_key_extraction_u32_Lambda_Lambda_u32, __try_key_extraction_u32_Lambda_e30d,
    __try_key_extraction_u64_Lambda_Lambda_u64_ref, __try_key_extraction_u8_Lambda_Lambda_u8_ref,
    __try_key_extraction_usize_Lambda_76ef, __try_key_extraction_usize_Lambda_7bb9,
    __try_key_extraction_usize_Lambda_8056, __try_key_extraction_usize_Lambda_8c02,
    __try_key_extraction_usize_Lambda_Lambda_usize_ref, __try_key_extraction_void_ptr_Lambda_Lambda_void_ptr,
    __try_key_extraction_void_ptr_Lambda_f8e2,
};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_AllocatedOperand, vector_ConstantOperand};
use crate::test_::unittests::copies::lib::map::{
    __lazy_synth_three_way_comparator_01d1, __lazy_synth_three_way_comparator_09de,
    __lazy_synth_three_way_comparator_1639, __lazy_synth_three_way_comparator_17ed,
    __lazy_synth_three_way_comparator_2194, __lazy_synth_three_way_comparator_30fb,
    __lazy_synth_three_way_comparator_3cb9, __lazy_synth_three_way_comparator_4701,
    __lazy_synth_three_way_comparator_4ab9, __lazy_synth_three_way_comparator_520e,
    __lazy_synth_three_way_comparator_5531, __lazy_synth_three_way_comparator_5a9e,
    __lazy_synth_three_way_comparator_6095, __lazy_synth_three_way_comparator_6f09,
    __lazy_synth_three_way_comparator_75f2, __lazy_synth_three_way_comparator_78b1,
    __lazy_synth_three_way_comparator_7f9b, __lazy_synth_three_way_comparator_8060,
    __lazy_synth_three_way_comparator_9876, __lazy_synth_three_way_comparator_99e1,
    __lazy_synth_three_way_comparator_9fa7, __lazy_synth_three_way_comparator_a161,
    __lazy_synth_three_way_comparator_a6eb, __lazy_synth_three_way_comparator_b5b6,
    __lazy_synth_three_way_comparator_d5cd, __lazy_synth_three_way_comparator_d5f9,
    __lazy_synth_three_way_comparator_dc40, __lazy_synth_three_way_comparator_dd60,
    __lazy_synth_three_way_comparator_ee97, __lazy_synth_three_way_comparator_f4ef, __map_value_compare_031b,
    __map_value_compare_07af, __map_value_compare_1076, __map_value_compare_64dd, __map_value_compare_7acf,
    __map_value_compare_CrashKeyId_5619, __map_value_compare_Key_pair_const_Key_Key_less_Key,
    __map_value_compare_ShuffleKey_4be5, __map_value_compare_i32_6246, __map_value_compare_i32_a580,
    __map_value_compare_i32_ae81, __map_value_compare_i32_b421, __map_value_compare_i32_c712,
    __map_value_compare_i32_f508, __map_value_compare_string_3fd5, __map_value_compare_string_515c,
    __map_value_compare_string_54a2, __map_value_compare_string_6397, __map_value_compare_string_f113,
    __map_value_compare_string_f17d, __map_value_compare_string_fd27, __map_value_compare_usize_60a3,
    __map_value_compare_usize_9fd6,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_Key_ref, tuple_MachineRepresentation_ref, tuple_ShuffleKey_ref, tuple_UseCounterFeature_ref,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator___tree_node_i32_void_ptr, ZoneAllocator_5bdf, ZoneAllocator_pair_const_i32_u32,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_e37d {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *const CopyAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2327 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *const MoveAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_const_NotAssignable_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *const NotAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_BasePage_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_f64_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_f32_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_i64_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_isize_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_RuneRange_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: RuneRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_i16_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_i8_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_fee5 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_const_Instruction_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_i32_string_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_d46e {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_i32_MoveOnlyType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_24d6 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_MutablePage_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_caf4 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_Constant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_54d3 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_Block_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_40e4 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_f348 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_9b1d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_e372 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_5cdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_7ddf {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_ExportSnapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_8d84 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_977d {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_CapturedOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_ce73 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_CanonicalTypeIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_usize_bool_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_usize_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_1750 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_usize_MoveOnlyType_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_b088 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_CrashKeyId_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_dc66 {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_UseCounterFeature_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_1bd3 {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_MachineRepresentation_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_0594 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_362a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_5996 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_0841,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_4573 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_ad1f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_Key_Key_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_Key_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_3c58 {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_ShuffleKey_6bb4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_u8_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_u64_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_u16_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_NormalPage_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_PositionTableEntry_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: PositionTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_Tagged_Smi_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: Tagged_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_Node_ptr_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *mut Node,
}

impl __tree_node_e37d {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const CopyAssignable { &raw mut (*this).__value_ }
}

impl __tree_node_2327 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const MoveAssignable { &raw mut (*this).__value_ }
}

impl __tree_node_const_NotAssignable_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const NotAssignable { &raw mut (*this).__value_ }
}

impl __tree_node_BasePage_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut BasePage { &raw mut (*this).__value_ }
}

impl __tree_node_f64_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut f64 { &raw mut (*this).__value_ }
}

impl __tree_node_f32_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut f32 { &raw mut (*this).__value_ }
}

impl __tree_node_i64_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut i64 { &raw mut (*this).__value_ }
}

impl __tree_node_isize_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut isize { &raw mut (*this).__value_ }
}

impl __tree_node_RuneRange_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut RuneRange { &raw mut (*this).__value_ }
}

impl __tree_node_i16_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut i16 { &raw mut (*this).__value_ }
}

impl __tree_node_i8_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut i8 { &raw mut (*this).__value_ }
}

impl __tree_node___value_type_i32_string_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_string { &raw mut (*this).__value_ }
}

impl __tree_node_d46e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_MoveOnlyType_i32 { &raw mut (*this).__value_ }
}

impl __tree_node_24d6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_MutablePage_ptr { &raw mut (*this).__value_ }
}

impl __tree_node_caf4 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_Constant { &raw mut (*this).__value_ }
}

impl __tree_node_54d3 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_Block_ptr { &raw mut (*this).__value_ }
}

impl __tree_node_40e4 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Value { &raw mut (*this).__value_ }
}

impl __tree_node_f348 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_9b1d { &raw mut (*this).__value_ }
}

impl __tree_node_e372 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_5cdf { &raw mut (*this).__value_ }
}

impl __tree_node_7ddf {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_ExportSnapshot { &raw mut (*this).__value_ }
}

impl __tree_node_8d84 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Global_Module { &raw mut (*this).__value_ }
}

impl __tree_node_977d {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_CapturedOperation { &raw mut (*this).__value_ }
}

impl __tree_node_c7d7 {
    #[inline]
    pub unsafe fn __Cr___get_value_bec2b(this: *mut Self) -> *mut pair_const_string_JsonValue {
        &raw mut (*this).__value_
    }
}

impl __tree_node_ce73 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_CanonicalTypeIndex {
        &raw mut (*this).__value_
    }
}

impl __tree_node___value_type_usize_bool_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_bool { &raw mut (*this).__value_ }
}

impl __tree_node_1750 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_MoveOnlyType_usize { &raw mut (*this).__value_ }
}

impl __tree_node_b088 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_CrashKeyId_string { &raw mut (*this).__value_ }
}

impl __tree_node_dc66 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_UseCounterFeature_i32 { &raw mut (*this).__value_ }
}

impl __tree_node_1bd3 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_MachineRepresentation_i32 {
        &raw mut (*this).__value_
    }
}

impl __tree_node_0594 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_362a { &raw mut (*this).__value_ }
}

impl __tree_node_5996 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_0841 { &raw mut (*this).__value_ }
}

impl __tree_node_4573 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_ad1f { &raw mut (*this).__value_ }
}

impl __tree_node___value_type_Key_Key_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_Key_Key { &raw mut (*this).__value_ }
}

impl __tree_node_3c58 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_ShuffleKey_6bb4 { &raw mut (*this).__value_ }
}

impl __tree_node_u8_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut u8 { &raw mut (*this).__value_ }
}

impl __tree_node_u64_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut u64 { &raw mut (*this).__value_ }
}

impl __tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut u16 { &raw mut (*this).__value_ }
}

impl __tree_node_NormalPage_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut NormalPage { &raw mut (*this).__value_ }
}

impl __tree_node_PositionTableEntry_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut PositionTableEntry { &raw mut (*this).__value_ }
}

impl __tree_node_Tagged_Smi_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut Tagged_Smi { &raw mut (*this).__value_ }
}

impl __tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut Node { &raw mut (*this).__value_ }
}

impl __tree_node_e37d {
    #[inline]
    pub unsafe fn ctor_2023(this: *mut Self, __na: allocator_7a9c, __args: *const CopyAssignable) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2c66::construct_127a(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_2327 {
    #[inline]
    pub unsafe fn ctor_e6bc(this: *mut Self, __na: allocator_154b, __args: *const MoveAssignable) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d9f6::construct_3e99(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_const_NotAssignable_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_9329(this: *mut Self, __na: allocator_0d14, __args: *const NotAssignable) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1ab6::construct_d9d0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_BasePage_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_f4e1(this: *mut Self, __na: allocator_1c61, __args: *mut BasePage) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4f89::construct_BasePage_ptr_BasePage_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_f64_void_ptr {
    #[inline]
    pub unsafe fn ctor_5629(this: *mut Self, __na: allocator___tree_node_f64_void_ptr, __args: f64) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_b033::construct_f64_f64_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_f32_void_ptr {
    #[inline]
    pub unsafe fn ctor_b890(this: *mut Self, __na: allocator___tree_node_f32_void_ptr, __args: f32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_087d::construct_f32_f32_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_3995(this: *mut Self, __na: allocator___tree_node_i32_void_ptr, __args: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_0544::construct_i32_i32_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_331e(this: *mut Self, __na: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr, __args: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_b004::construct_i32_i32_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_i64_void_ptr {
    #[inline]
    pub unsafe fn ctor_191d(this: *mut Self, __na: allocator___tree_node_i64_void_ptr, __args: i64) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4237::construct_i64_i64_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_isize_void_ptr {
    #[inline]
    pub unsafe fn ctor_e160(this: *mut Self, __na: allocator___tree_node_isize_void_ptr, __args: isize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_21a6::construct_isize_isize_ref_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_b3c0(this: *mut Self, __na: allocator___tree_node_isize_void_ptr, __args: isize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_21a6::construct_isize_isize_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_RuneRange_void_ptr {
    #[inline]
    pub unsafe fn ctor_a9c1(this: *mut Self, __na: allocator___tree_node_RuneRange_void_ptr, __args: RuneRange) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_72bf::construct_RuneRange_RuneRange_ref_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_412e(this: *mut Self, __na: allocator___tree_node_RuneRange_void_ptr, __args: RuneRange) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_72bf::construct_RuneRange_RuneRange_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_i16_void_ptr {
    #[inline]
    pub unsafe fn ctor_6c59(this: *mut Self, __na: allocator___tree_node_i16_void_ptr, __args: i16) {
        let made_1 = __tree_node_base_void_ptr::__Cr_new_4c43c();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        allocator_traits_60d7::construct_i16_i16_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_i8_void_ptr {
    #[inline]
    pub unsafe fn ctor_2652(this: *mut Self, __na: allocator___tree_node_i8_void_ptr, __args: i8) {
        let made_1 = __tree_node_base_void_ptr::__Cr_new_4c43c();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        allocator_traits_e333::construct_i8_i8_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_i32_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_43ca(this: *mut Self, __na: allocator_dba3, __args: i32, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_903d(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_361b(this: *mut Self, __na: allocator_dba3, __args: pair_const_i32_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_cf1c(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_23da(
        this: *mut Self,
        __na: allocator_dba3,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_63f4(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_9824(
        this: *mut Self,
        __na: allocator_dba3,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: __Cr_tuple_i32_ref_2c637,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_b77d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_f4c9(
        this: *mut Self,
        __na: allocator_dba3,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_7cb02,
        __args_4: __Cr_tuple_i32_ref_42602,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_7005(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_a2f0(this: *mut Self, __na: allocator_dba3, __args: i32, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_pair_const_i32_i32_i32_ref_i32_0(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_4fa5(this: *mut Self, __na: allocator_dba3, __args: pair_const_i32_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_623f::construct_3e00(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_b089(this: *mut Self, __na: *mut ZoneAllocator_5546, __args: i32, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_78ff::construct_3b0f(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_eeed(this: *mut Self, __na: *mut ZoneAllocator_5546, __args: pair_const_i32_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_78ff::construct_f09f(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_i32_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_a9fb(
        this: *mut Self,
        __na: allocator_d23a,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_a763::construct_a3ff(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_6fbc(
        this: *mut Self,
        __na: allocator_d23a,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_7cb02,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_a763::construct_22b8(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_i32_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_9b0e(this: *mut Self, __na: *mut ZoneAllocator_5bdf, __args: i32, __args_3: u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_431e::construct_91fa(__na, Self::__get_value(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_aca6(this: *mut Self, __na: *mut ZoneAllocator_5bdf, __args: pair_const_i32_u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_431e::construct_c322(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_24ac(this: *mut Self, __na: *mut ZoneAllocator_5bdf, __args: i32, __args_3: u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_431e::construct_6014(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_d46e {
    #[inline]
    pub unsafe fn ctor_1c6c(
        this: *mut Self,
        __na: allocator_e7c9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_3ac8::construct_f4c8(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_5a41(this: *mut Self, __na: allocator_e7c9, __args: *mut pair_const_i32_MoveOnlyType_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_3ac8::construct_b507(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_24d6 {
    #[inline]
    pub unsafe fn ctor_46be(
        this: *mut Self,
        __na: allocator_8295,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_289a::construct_2431(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_caf4 {
    #[inline]
    pub unsafe fn ctor_413b(this: *mut Self, __na: allocator_c204, __args: *mut pair_i32_Constant) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_7139::construct_a11a(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_54d3 {
    #[inline]
    pub unsafe fn ctor_ac7e(
        this: *mut Self,
        __na: allocator_0e9e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1842::construct_1c17(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_b372(this: *mut Self, __na: allocator_0e9e, __args: pair_const_i32_Block_ptr) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1842::construct_909c(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_40e4 {
    #[inline]
    pub unsafe fn ctor_1372(this: *mut Self, __na: allocator_856a, __args: *mut pair_string_Value) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_5ee9::construct_d319(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_string_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_066d(
        this: *mut Self,
        __na: allocator_ef50,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4d06::construct_d1dc(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_ac4a(this: *mut Self, __na: allocator_ef50, __args: *mut pair_const_string_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4d06::construct_1001(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_f348 {
    #[inline]
    pub unsafe fn ctor_b98f(
        this: *mut Self,
        __na: allocator_c820,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d581::construct_ca3a(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_e372 {
    #[inline]
    pub unsafe fn ctor_5d1a(
        this: *mut Self,
        __na: allocator_176d,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_9089::construct_b075(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_7ddf {
    #[inline]
    pub unsafe fn ctor_e61b(
        this: *mut Self,
        __na: allocator_3e41,
        __args: *const string,
        __args_3: *mut ModuleGraphTest_ExportSnapshot,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_382c::construct_1c48(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_8d84 {
    #[inline]
    pub unsafe fn ctor_e63b(this: *mut Self, __na: allocator_5891, __args: *mut string, __args_3: *mut Global_Module) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_9a8d::construct_f66b(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_977d {
    #[inline]
    pub unsafe fn ctor_32b7(
        this: *mut Self,
        __na: allocator_f882,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_3b62::construct_c1ab(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_5f24(this: *mut Self, __na: allocator_f882, __args: *mut pair_const_string_CapturedOperation) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_3b62::construct_990d(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_c7d7 {
    #[inline]
    pub unsafe fn ctor_720f(
        this: *mut Self,
        __na: allocator_4e6e,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_04c6::construct_5bc3(__na, Self::__Cr___get_value_bec2b(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_ce73 {
    #[inline]
    pub unsafe fn ctor_18f9(this: *mut Self, __na: allocator_36cd, __args: *mut pair_string_CanonicalTypeIndex) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_20f0::construct_25de(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_u32_i32_void_ptr {
    #[inline]
    pub unsafe fn ctor_e3dc(this: *mut Self, __na: allocator_6c41, __args: pair_const_u32_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8989::construct_33b6(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_fa79 {
    #[inline]
    pub unsafe fn ctor_0f81(
        this: *mut Self,
        __na: allocator_0769,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_u32_ref_e6c8d,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d942::construct_c2aa(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_usize_bool_void_ptr {
    #[inline]
    pub unsafe fn ctor_873d(
        this: *mut Self,
        __na: allocator_8435,
        __args: piecewise_construct_t,
        __args_3: tuple_usize_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_7925::construct_97e0(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_89ce(
        this: *mut Self,
        __na: allocator_8435,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_usize_ref_70780,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_7925::construct_9dc6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_1750 {
    #[inline]
    pub unsafe fn ctor_d9e5(this: *mut Self, __na: allocator_94d0, __args: *mut pair_const_usize_MoveOnlyType_usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_55f2::construct_81c8(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_6dc5(this: *mut Self, __na: allocator_94d0, __args: usize, __args_3: *mut MoveOnlyType_usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_55f2::construct_3ebf(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_b088 {
    #[inline]
    pub unsafe fn ctor_60db(this: *mut Self, __na: allocator_88eb, __args: *mut pair_const_CrashKeyId_string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_9b20::construct_21d0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_dc66 {
    #[inline]
    pub unsafe fn ctor_d5ac(
        this: *mut Self,
        __na: allocator_2c6d,
        __args: piecewise_construct_t,
        __args_3: tuple_UseCounterFeature_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2ebf::construct_764a(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_1bd3 {
    #[inline]
    pub unsafe fn ctor_b704(this: *mut Self, __na: allocator_ef4a, __args: pair_const_MachineRepresentation_i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_43be::construct_e612(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_e054(this: *mut Self, __na: allocator_ef4a, __args: MachineRepresentation, __args_3: i32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_43be::construct_f2ca(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_0594 {
    #[inline]
    pub unsafe fn ctor_2b08(
        this: *mut Self,
        __na: allocator_87bb,
        __args: piecewise_construct_t,
        __args_3: tuple_MachineRepresentation_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1b3c::construct_55d9(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_704d(
        this: *mut Self,
        __na: allocator_87bb,
        __args: MachineRepresentation,
        __args_3: *mut vector_AllocatedOperand,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1b3c::construct_d790(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_5996 {
    #[inline]
    pub unsafe fn ctor_9615(
        this: *mut Self,
        __na: allocator_6e99,
        __args: piecewise_construct_t,
        __args_3: tuple_MachineRepresentation_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f050::construct_754a(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_33c8(
        this: *mut Self,
        __na: allocator_6e99,
        __args: MachineRepresentation,
        __args_3: *mut vector_ConstantOperand,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f050::construct_cf5c(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_4573 {
    #[inline]
    pub unsafe fn ctor_a62d(this: *mut Self, __na: allocator_910e, __args: pair_998d) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_69af::construct_6d4e(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_Key_Key_void_ptr {
    #[inline]
    pub unsafe fn ctor_ebc4(this: *mut Self, __na: allocator_0e19, __args: *const pair_const_Key_Key) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4776::construct_2274(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_cf32(
        this: *mut Self,
        __na: allocator_0e19,
        __args: piecewise_construct_t,
        __args_3: tuple_Key_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4776::construct_d7e2(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_3c58 {
    #[inline]
    pub unsafe fn ctor_a3e4(this: *mut Self, __na: allocator_e324, __args: *const pair_const_ShuffleKey_6bb4) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_e4ce::construct_b60e(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_e11e(
        this: *mut Self,
        __na: allocator_e324,
        __args: piecewise_construct_t,
        __args_3: tuple_ShuffleKey_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_e4ce::construct_f185(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_u8_void_ptr {
    #[inline]
    pub unsafe fn ctor_f452(this: *mut Self, __na: allocator___tree_node_u8_void_ptr, __args: u8) {
        let made_1 = __tree_node_base_void_ptr::__Cr_new_4c43c();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        allocator_traits_2da6::construct_u8_u8_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_caf4(this: *mut Self, __na: allocator___tree_node_u32_void_ptr, __args: u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f64e::construct_u32_u32_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_u64_void_ptr {
    #[inline]
    pub unsafe fn ctor_471e(this: *mut Self, __na: allocator___tree_node_u64_void_ptr, __args: u64) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_41ab::construct_u64_u64_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_usize_void_ptr {
    #[inline]
    pub unsafe fn ctor_0791(this: *mut Self, __na: allocator___tree_node_usize_void_ptr, __args: usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_7d7f::construct_usize_usize_0(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_2d96(this: *mut Self, __na: StrongRootAllocator___tree_node_usize_void_ptr, __args: usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_eeed::construct_usize_usize_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_u16_void_ptr {
    #[inline]
    pub unsafe fn ctor_b4c5(this: *mut Self, __na: allocator___tree_node_u16_void_ptr, __args: u16) {
        let made_1 = __tree_node_base_void_ptr::__Cr_new_4c43c();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        allocator_traits_87e7::construct_u16_u16_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_NormalPage_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_1711(this: *mut Self, __na: allocator_b59d, __args: *mut NormalPage) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f046::construct_NormalPage_ptr_NormalPage_ptr_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_PositionTableEntry_void_ptr {
    #[inline]
    pub unsafe fn ctor_b065(this: *mut Self, __na: allocator_b7cd, __args: PositionTableEntry) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_0a22::construct_2125(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_Tagged_Smi_void_ptr {
    #[inline]
    pub unsafe fn ctor_45d1(this: *mut Self, __na: allocator___tree_node_Tagged_Smi_void_ptr, __args: Tagged_Smi) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4bd9::construct_Tagged_Smi_Tagged_Smi_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_InstructionOperand_void_ptr {
    #[inline]
    pub unsafe fn ctor_d4c5(this: *mut Self, __na: allocator_570f, __args: InstructionOperand) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_25f8::construct_6c54(__na, Self::__get_value(this), __args);
    }
}

impl crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_eca9(
        this: *mut Self,
        __na: allocator___tree_node_Node_ptr_void_ptr,
        __args: *mut crate::src::compiler::node::Node,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2277::construct_Node_ptr_Node_ptr_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn ctor_f80c(this: *mut Self, __na: allocator___tree_node_OpIndex_void_ptr, __args: OpIndex) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d12e::construct_OpIndex_OpIndex_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_9562(
        this: *mut Self,
        __na: crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
        __args: *mut Node,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_dd06::construct_Node_ptr_Node_ptr_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_c1b5(this: *mut Self, __na: allocator___tree_node_void_ptr_void_ptr, __args: *mut rt::c_void) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d040::construct_void_ptr_void_ptr_0(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_4bed {
    pub __na_: *mut allocator_7a9c,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_e259 {
    pub __na_: *mut allocator_154b,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_5c23 {
    pub __na_: *mut allocator_0d14,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_555e {
    pub __na_: *mut allocator_1c61,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f815 {
    pub __na_: *mut allocator___tree_node_f64_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_4b8f {
    pub __na_: *mut allocator___tree_node_f32_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_2150 {
    pub __na_: *mut allocator___tree_node_i64_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_6f27 {
    pub __na_: *mut allocator___tree_node_isize_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f0c8 {
    pub __na_: *mut allocator___tree_node_RuneRange_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_c7c3 {
    pub __na_: *mut allocator___tree_node_i16_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_4aa8 {
    pub __na_: *mut allocator___tree_node_i8_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_7c21 {
    pub __na_: *mut allocator_d23a,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_9202 {
    pub __na_: *mut allocator_e7c9,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_befc {
    pub __na_: *mut allocator_8295,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b4dd {
    pub __na_: *mut allocator_c204,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_110c {
    pub __na_: *mut allocator_0e9e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_bb7a {
    pub __na_: *mut allocator_856a,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f14d {
    pub __na_: *mut allocator_c820,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b1c8 {
    pub __na_: *mut allocator_176d,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_955b {
    pub __na_: *mut allocator_3e41,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_e115 {
    pub __na_: *mut allocator_5891,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_805d {
    pub __na_: *mut allocator_f882,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_6e4f {
    pub __na_: *mut allocator_36cd,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_75f7 {
    pub __na_: *mut allocator_8435,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_9481 {
    pub __na_: *mut allocator_94d0,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_97c6 {
    pub __na_: *mut allocator_88eb,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_af5b {
    pub __na_: *mut allocator_2c6d,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_c91b {
    pub __na_: *mut allocator_ef4a,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_0993 {
    pub __na_: *mut allocator_87bb,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_3aa6 {
    pub __na_: *mut allocator_6e99,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_0c3d {
    pub __na_: *mut allocator_910e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_7f88 {
    pub __na_: *mut allocator_0e19,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_7cf6 {
    pub __na_: *mut allocator_e324,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_ec89 {
    pub __na_: *mut allocator___tree_node_u8_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_8b2e {
    pub __na_: *mut allocator___tree_node_u64_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_60fd {
    pub __na_: *mut allocator___tree_node_u16_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_bd0e {
    pub __na_: *mut allocator_b59d,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b2ca {
    pub __na_: *mut allocator_b7cd,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_de5e {
    pub __na_: *mut allocator___tree_node_Tagged_Smi_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_acfc {
    pub __na_: *mut allocator_570f,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_86c0 {
    pub __na_: *mut allocator___tree_node_OpIndex_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_e1e8 {
    pub __na_: *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_67a6 {
    pub __na_: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_bb69 {
    pub __na_: *mut StrongRootAllocator___tree_node_usize_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_39a6 {
    pub __na_: *mut ZoneAllocator_5bdf,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_4bed {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_7a9c, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_e259 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_154b, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_5c23 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_0d14, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_555e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1c61, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f815 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_f64_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_4b8f {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_f32_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_2150 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_i64_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_6f27 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_isize_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f0c8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_RuneRange_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_c7c3 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_i16_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_4aa8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_i8_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_7c21 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_d23a, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_9202 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e7c9, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_befc {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_8295, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b4dd {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c204, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_110c {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_0e9e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_bb7a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_856a, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f14d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c820, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b1c8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_176d, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_955b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3e41, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_e115 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5891, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_805d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_f882, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_3916 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_4e6e_ref_bool_516d8(__na: *mut allocator_4e6e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_6e4f {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_36cd, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_75f7 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_8435, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_9481 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_94d0, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_97c6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_88eb, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_af5b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2c6d, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_c91b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ef4a, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_0993 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_87bb, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_3aa6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_6e99, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_0c3d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_910e, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_7f88 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_0e19, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_7cf6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e324, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_ec89 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_u8_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_8b2e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_u64_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_60fd {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_u16_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_bd0e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_b59d, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b2ca {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_b7cd, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_de5e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_Tagged_Smi_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_acfc {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_570f, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_86c0 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_OpIndex_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_e1e8 {
    #[inline]
    pub unsafe fn new(
        __na: *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
        __val: bool,
    ) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_67a6 {
    #[inline]
    pub unsafe fn new(__na: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_bb69 {
    #[inline]
    pub unsafe fn new(__na: *mut StrongRootAllocator___tree_node_usize_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_39a6 {
    #[inline]
    pub unsafe fn new(__na: *mut ZoneAllocator_5bdf, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_4bed {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_e37d) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_2c66::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_e259 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_2327) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_d9f6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_5c23 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_const_NotAssignable_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_1ab6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_555e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_BasePage_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4f89::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f815 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_f64_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_b033::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_4b8f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_f32_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_087d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_2150 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_i64_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4237::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_6f27 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_isize_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_21a6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f0c8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_RuneRange_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_72bf::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_c7c3 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_i16_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_60d7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_4aa8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_i8_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_e333::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_7c21 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_i32_string_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_a763::destroy_pair_const_i32_string_0(
                *(*this).__na_,
                __tree_node___value_type_i32_string_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_a763::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_9202 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_d46e) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_3ac8::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_befc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_24d6) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_289a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_b4dd {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_caf4) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_7139::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_110c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_54d3) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_1842::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_bb7a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_40e4) {
        if (*this).__value_constructed {
            allocator_traits_5ee9::destroy_pair_const_string_Value_0(
                *(*this).__na_,
                __tree_node_40e4::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_5ee9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f14d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_f348) {
        if (*this).__value_constructed {
            allocator_traits_d581::destroy_3372(*(*this).__na_, __tree_node_f348::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_d581::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_b1c8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_e372) {
        if (*this).__value_constructed {
            allocator_traits_9089::destroy_f2ab(*(*this).__na_, __tree_node_e372::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_9089::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_955b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_7ddf) {
        if (*this).__value_constructed {
            allocator_traits_382c::destroy_9d6f(*(*this).__na_, __tree_node_7ddf::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_382c::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_e115 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_8d84) {
        if (*this).__value_constructed {
            allocator_traits_9a8d::destroy_c37b(*(*this).__na_, __tree_node_8d84::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_9a8d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_805d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_977d) {
        if (*this).__value_constructed {
            allocator_traits_3b62::destroy_e879(*(*this).__na_, __tree_node_977d::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_3b62::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_6e4f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_ce73) {
        if (*this).__value_constructed {
            allocator_traits_20f0::destroy_07cc(*(*this).__na_, __tree_node_ce73::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_20f0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_75f7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_usize_bool_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_7925::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_9481 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_1750) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_55f2::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_97c6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_b088) {
        if (*this).__value_constructed {
            allocator_traits_9b20::destroy_pair_const_CrashKeyId_string_0(
                *(*this).__na_,
                __tree_node_b088::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_9b20::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_af5b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_dc66) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_2ebf::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_c91b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_1bd3) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_43be::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_0993 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_0594) {
        if (*this).__value_constructed {
            allocator_traits_1b3c::destroy_1213(*(*this).__na_, __tree_node_0594::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_1b3c::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_3aa6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_5996) {
        if (*this).__value_constructed {
            allocator_traits_f050::destroy_1b49(*(*this).__na_, __tree_node_5996::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_f050::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_0c3d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_4573) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_69af::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_7f88 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_Key_Key_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4776::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_7cf6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_3c58) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_e4ce::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_ec89 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_u8_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_2da6::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_8b2e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_u64_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_41ab::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_60fd {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_u16_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_87e7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_bd0e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_NormalPage_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_f046::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_b2ca {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_PositionTableEntry_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_0a22::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_de5e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_Tagged_Smi_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4bd9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_acfc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_InstructionOperand_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_25f8::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_86c0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_OpIndex_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_d12e::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_e1e8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_Node_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_dd06::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_67a6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_i32_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_b004::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_bb69 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_usize_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_eeed::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_c95c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_669c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_fc4b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_BasePage_ptr_5387 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_f64_cf1f {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_f32_0d29 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_i64_2685 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_isize_eb40 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_RuneRange_33a8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_i16_fd76 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_i8_f7c6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_f4c3 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5447 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_94fa {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_e4d2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_00d9 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5292 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5040 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a5d0 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_7924 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_9bf2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_03f3 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_1ae8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5d76 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_ae44 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_7f32 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_dbbf {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a877 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_b035 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_35ef {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_b2cb {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_42c5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_33c5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_u8_07f8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_u64_778a {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_u16_63a2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_NormalPage_ptr_4177 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_8062 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_Tagged_Smi_4960 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_Node_ptr_4aab {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_730f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_iterator_ae44 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_MutablePage_ptr {
        __tree_node_24d6::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_Block_ptr {
        __tree_node_54d3::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_5040 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_9b1d {
        __tree_node_f348::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_7924 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_ExportSnapshot {
        __tree_node_7ddf::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_9bf2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_Global_Module {
        __tree_node_8d84::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CapturedOperation {
        __tree_node_977d::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_1ae8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CanonicalTypeIndex {
        __tree_node_ce73::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_0c80 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_i32 {
        __tree_node___value_type_u32_i32_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_bool {
        __tree_node___value_type_usize_bool_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_ae44 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_MoveOnlyType_usize {
        __tree_node_1750::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_a877 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MachineRepresentation_i32 {
        __tree_node_1bd3::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_b035 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_362a { __tree_node_0594::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_35ef {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_0841 { __tree_node_5996::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_b2cb {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_ad1f { __tree_node_4573::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Key_Key {
        __tree_node___value_type_Key_Key_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_f4c3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_string {
        pointer_traits_pair_const_i32_string_ptr::pointer_to(__tree_node___value_type_i32_string_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_MoveOnlyType_i32 {
        pointer_traits_74c6::pointer_to(__tree_node_d46e::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_MutablePage_ptr {
        pointer_traits_e6a3::pointer_to(__tree_node_24d6::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Block_ptr {
        pointer_traits_pair_const_i32_Block_ptr_ptr::pointer_to(__tree_node_54d3::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_988f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_i32 {
        pointer_traits_pair_const_string_i32_ptr::pointer_to(__tree_node___value_type_string_i32_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_iterator_5040 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_9b1d {
        pointer_traits_13d8::pointer_to(__tree_node_f348::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_a5d0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_5cdf {
        pointer_traits_993d::pointer_to(__tree_node_e372::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_CapturedOperation {
        pointer_traits_e316::pointer_to(__tree_node_977d::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_ac8ec(this: *const Self) -> *mut pair_const_string_JsonValue {
        pointer_traits_pair_const_string_JsonValue_ptr::__Cr_pointer_to_pair_const_string_JsonValue_ref_69e60(
            __tree_node_c7d7::__Cr___get_value_bec2b(Self::__Cr___get_np_const_54239(this)),
        )
    }
}

impl __tree_iterator_e863 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_CompilationPriority {
        pointer_traits_223c::pointer_to(__tree_node_fa79::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_bool {
        pointer_traits_pair_const_usize_bool_ptr::pointer_to(__tree_node___value_type_usize_bool_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_iterator_dbbf {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_UseCounterFeature_i32 {
        pointer_traits_de55::pointer_to(__tree_node_dc66::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_b035 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_362a {
        pointer_traits_96b0::pointer_to(__tree_node_0594::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_35ef {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_0841 {
        pointer_traits_f17e::pointer_to(__tree_node_5996::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Key_Key {
        pointer_traits_pair_const_Key_Key_ptr::pointer_to(__tree_node___value_type_Key_Key_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_iterator_33c5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_ShuffleKey_6bb4 {
        pointer_traits_e57b::pointer_to(__tree_node_3c58::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_c95c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_669c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_fc4b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_RuneRange_33a8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_8063 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_0c80 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_string_d3f1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_usize_c8e3 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_b2cb_ref(__x: __tree_iterator_b2cb, __y: __tree_iterator_b2cb) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_42c5_ref(__x: __tree_iterator_42c5, __y: __tree_iterator_42c5) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_5d76_ref(__x: __tree_iterator_5d76, __y: __tree_iterator_5d76) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_i32_4dcd_ref(__x: __tree_iterator_i32_4dcd, __y: __tree_iterator_i32_4dcd) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_ae44_ref(__x: __tree_iterator_ae44, __y: __tree_iterator_ae44) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_8063_ref(__x: __tree_iterator_8063, __y: __tree_iterator_8063) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_669c_ref(__x: __tree_iterator_669c, __y: __tree_iterator_669c) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_usize_c8e3_ref(
    __x: __tree_iterator_usize_c8e3,
    __y: __tree_iterator_usize_c8e3,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_c95c_ref(__x: __tree_iterator_c95c, __y: __tree_iterator_c95c) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_0c80_ref(__x: __tree_iterator_0c80, __y: __tree_iterator_0c80) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_b035_ref(__x: __tree_iterator_b035, __y: __tree_iterator_b035) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_94fa_ref(__x: __tree_iterator_94fa, __y: __tree_iterator_94fa) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_7924_ref(__x: __tree_iterator_7924, __y: __tree_iterator_7924) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_9bf2_ref(__x: __tree_iterator_9bf2, __y: __tree_iterator_9bf2) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_5040_ref(__x: __tree_iterator_5040, __y: __tree_iterator_5040) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_fc4b_ref(__x: __tree_iterator_fc4b, __y: __tree_iterator_fc4b) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_35ef_ref(__x: __tree_iterator_35ef, __y: __tree_iterator_35ef) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_03f3, __y: __tree_iterator_03f3) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_ne___tree_iterator_b2cb_ref(__x: __tree_iterator_b2cb, __y: __tree_iterator_b2cb) -> bool {
    !op_eq___tree_iterator_b2cb_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_42c5_ref(__x: __tree_iterator_42c5, __y: __tree_iterator_42c5) -> bool {
    !op_eq___tree_iterator_42c5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_5d76_ref(__x: __tree_iterator_5d76, __y: __tree_iterator_5d76) -> bool {
    !op_eq___tree_iterator_5d76_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_0c80, __y: __tree_iterator_0c80) -> bool {
    !op_eq___tree_iterator_0c80_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_94fa_ref(__x: __tree_iterator_94fa, __y: __tree_iterator_94fa) -> bool {
    !op_eq___tree_iterator_94fa_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_9bf2_ref(__x: __tree_iterator_9bf2, __y: __tree_iterator_9bf2) -> bool {
    !op_eq___tree_iterator_9bf2_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_35ef_ref(__x: __tree_iterator_35ef, __y: __tree_iterator_35ef) -> bool {
    !op_eq___tree_iterator_35ef_ref(__x, __y)
}

impl __tree_iterator_c95c {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_e37d) -> Self { Self { __ptr_: __static_fancy_pointer_cast_7239(__p) } }
}

impl __tree_iterator_669c {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_2327) -> Self { Self { __ptr_: __static_fancy_pointer_cast_c5dd(__p) } }
}

impl __tree_iterator_fc4b {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_const_NotAssignable_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_0154(__p) }
    }
}

impl __tree_iterator_BasePage_ptr_5387 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_BasePage_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c6fd(__p) }
    }
}

impl __tree_iterator_f64_cf1f {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_f64_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_d28b(__p) }
    }
}

impl __tree_iterator_f32_0d29 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_f32_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_87d9(__p) }
    }
}

impl __tree_iterator_i64_2685 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_i64_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_5101(__p) }
    }
}

impl __tree_iterator_isize_eb40 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_isize_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_3aad(__p) }
    }
}

impl __tree_iterator_RuneRange_33a8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_RuneRange_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_8162(__p) }
    }
}

impl __tree_iterator_i16_fd76 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_i16_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_cc31(__p) }
    }
}

impl __tree_iterator_i8_f7c6 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_i8_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c72a(__p) }
    }
}

impl __tree_iterator_f4c3 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_i32_string_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_a71e(__p) }
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn new___tree_node_d46e_ptr(__p: *mut __tree_node_d46e) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_d87a(__p) }
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_24d6) -> Self { Self { __ptr_: __static_fancy_pointer_cast_3e70(__p) } }
}

impl __tree_iterator_e4d2 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_caf4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_45f4(__p) } }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn new___tree_node_54d3_ptr(__p: *mut __tree_node_54d3) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_8cba(__p) }
    }
}

impl __tree_iterator_5292 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_40e4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_ad2d(__p) } }
}

impl __tree_iterator_5040 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_f348) -> Self { Self { __ptr_: __static_fancy_pointer_cast_c78f(__p) } }
}

impl __tree_iterator_a5d0 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_e372) -> Self { Self { __ptr_: __static_fancy_pointer_cast_4792(__p) } }
}

impl __tree_iterator_7924 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_7ddf) -> Self { Self { __ptr_: __static_fancy_pointer_cast_9eb7(__p) } }
}

impl __tree_iterator_9bf2 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_8d84) -> Self { Self { __ptr_: __static_fancy_pointer_cast_64d8(__p) } }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn new___tree_node_977d_ptr(__p: *mut __tree_node_977d) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b516(__p) }
    }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_c7d7_ptr_a7e4e(__p: *mut __tree_node_c7d7) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_5c1a(__p) }
    }
}

impl __tree_iterator_1ae8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_ce73) -> Self { Self { __ptr_: __static_fancy_pointer_cast_2f0b(__p) } }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_usize_bool_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b85f(__p) }
    }
}

impl __tree_iterator_ae44 {
    #[inline]
    pub unsafe fn new___tree_node_1750_ptr(__p: *mut __tree_node_1750) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_8b2d(__p) }
    }
}

impl __tree_iterator_7f32 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_b088) -> Self { Self { __ptr_: __static_fancy_pointer_cast_a569(__p) } }
}

impl __tree_iterator_dbbf {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_dc66) -> Self { Self { __ptr_: __static_fancy_pointer_cast_d407(__p) } }
}

impl __tree_iterator_a877 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_1bd3) -> Self { Self { __ptr_: __static_fancy_pointer_cast_592d(__p) } }
}

impl __tree_iterator_b035 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0594) -> Self { Self { __ptr_: __static_fancy_pointer_cast_a8b4(__p) } }
}

impl __tree_iterator_35ef {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_5996) -> Self { Self { __ptr_: __static_fancy_pointer_cast_d797(__p) } }
}

impl __tree_iterator_b2cb {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_4573) -> Self { Self { __ptr_: __static_fancy_pointer_cast_060b(__p) } }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_Key_Key_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_532d(__p) }
    }
}

impl __tree_iterator_33c5 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_3c58) -> Self { Self { __ptr_: __static_fancy_pointer_cast_f7fc(__p) } }
}

impl __tree_iterator_u8_07f8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_u8_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_1b63(__p) }
    }
}

impl __tree_iterator_u64_778a {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_u64_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b288(__p) }
    }
}

impl __tree_iterator_u16_63a2 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_u16_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_9205(__p) }
    }
}

impl __tree_iterator_NormalPage_ptr_4177 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_NormalPage_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_1869(__p) }
    }
}

impl __tree_iterator_8062 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_PositionTableEntry_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_a177(__p) }
    }
}

impl __tree_iterator_Tagged_Smi_4960 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_Tagged_Smi_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_4698(__p) }
    }
}

impl __tree_iterator_Node_ptr_4aab {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_Node_ptr_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_ce96(__p) }
    }
}

impl __tree_iterator_c95c {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_669c {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_fc4b {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_BasePage_ptr_5387 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_f64_cf1f {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_f32_0d29 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_i64_2685 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_isize_eb40 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_RuneRange_33a8 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_i16_fd76 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_i8_f7c6 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_8063 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_5292 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_5040 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_7924 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_9bf2 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_0c80 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_ae44 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a877 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_b035 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_35ef {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_b2cb {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_33c5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_u8_07f8 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_u64_778a {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_u16_63a2 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_8062 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_Tagged_Smi_4960 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_f4c3 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_i32_string_void_ptr {
        __static_fancy_pointer_cast_7b99((*this).__ptr_)
    }
}

impl __tree_iterator_5447 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d46e {
        __static_fancy_pointer_cast_5508((*this).__ptr_)
    }
}

impl __tree_iterator_94fa {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_24d6 {
        __static_fancy_pointer_cast_c4df((*this).__ptr_)
    }
}

impl __tree_iterator_00d9 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_54d3 {
        __static_fancy_pointer_cast_7557((*this).__ptr_)
    }
}

impl __tree_iterator_5040 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_f348 {
        __static_fancy_pointer_cast_4a6c((*this).__ptr_)
    }
}

impl __tree_iterator_a5d0 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_e372 {
        __static_fancy_pointer_cast_f6ba((*this).__ptr_)
    }
}

impl __tree_iterator_7924 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_7ddf {
        __static_fancy_pointer_cast_6b28((*this).__ptr_)
    }
}

impl __tree_iterator_9bf2 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8d84 {
        __static_fancy_pointer_cast_50f8((*this).__ptr_)
    }
}

impl __tree_iterator_03f3 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_977d {
        __static_fancy_pointer_cast_222d((*this).__ptr_)
    }
}

impl __tree_iterator_1821 {
    #[inline]
    pub unsafe fn __Cr___get_np_const_54239(this: *const Self) -> *mut __tree_node_c7d7 {
        __static_fancy_pointer_cast_f7f3((*this).__ptr_)
    }
}

impl __tree_iterator_1ae8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ce73 {
        __static_fancy_pointer_cast_51f3((*this).__ptr_)
    }
}

impl __tree_iterator_0c80 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        __static_fancy_pointer_cast_dc59((*this).__ptr_)
    }
}

impl __tree_iterator_e863 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_fa79 {
        __static_fancy_pointer_cast_719d((*this).__ptr_)
    }
}

impl __tree_iterator_5d76 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_usize_bool_void_ptr {
        __static_fancy_pointer_cast_f336((*this).__ptr_)
    }
}

impl __tree_iterator_ae44 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1750 {
        __static_fancy_pointer_cast_7d4c((*this).__ptr_)
    }
}

impl __tree_iterator_dbbf {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_dc66 {
        __static_fancy_pointer_cast_8893((*this).__ptr_)
    }
}

impl __tree_iterator_a877 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1bd3 {
        __static_fancy_pointer_cast_f400((*this).__ptr_)
    }
}

impl __tree_iterator_b035 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_0594 {
        __static_fancy_pointer_cast_adce((*this).__ptr_)
    }
}

impl __tree_iterator_35ef {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_5996 {
        __static_fancy_pointer_cast_5157((*this).__ptr_)
    }
}

impl __tree_iterator_b2cb {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_4573 {
        __static_fancy_pointer_cast_817c((*this).__ptr_)
    }
}

impl __tree_iterator_42c5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        __static_fancy_pointer_cast_b911((*this).__ptr_)
    }
}

impl __tree_iterator_33c5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_3c58 {
        __static_fancy_pointer_cast_a2ad((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_9ef8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_e4f5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_62c7 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_BasePage_ptr_d6b5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f64_282d {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f32_d918 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_i64_5b45 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_isize_503c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_RuneRange_47c9 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_i16_f842 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_i8_db20 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f7b5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_b51b {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_8b6e {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_6732 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_b957 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_d3b5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_da4d {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_9e97 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_badc {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f0c6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_17de {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_2fb6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_u8_7503 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_u64_2eff {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_u16_46ca {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_NormalPage_ptr_5424 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_5a1a {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_Tagged_Smi_9902 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_Node_ptr_e559 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_5da7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_const_iterator_8b6e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_const_iterator_d3b5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>() }
    }
}

impl __tree_const_iterator_9ef8 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_c95c) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_e4f5 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_669c) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_62c7 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_fc4b) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_BasePage_ptr_d6b5 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_BasePage_ptr_5387) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_f64_282d {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_f64_cf1f) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_f32_d918 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_f32_0d29) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_i64_5b45 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_i64_2685) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_isize_503c {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_isize_eb40) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_RuneRange_33a8) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_i16_f842 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_i16_fd76) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_i8_db20 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_i8_f7c6) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn new___tree_iterator_8063(__p: __tree_iterator_8063) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_f7b5 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_5447) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_b51b {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_94fa) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_5292) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_42c5) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_2fb6 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_33c5) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_u8_7503 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_u8_07f8) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_u64_2eff {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_u64_778a) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_u16_46ca {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_u16_63a2) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_NormalPage_ptr_5424 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_NormalPage_ptr_4177) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_5a1a {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_8062) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_Tagged_Smi_9902 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_Tagged_Smi_4960) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_Node_ptr_e559 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_Node_ptr_4aab) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_BasePage_ptr_d6b5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut BasePage {
        __tree_node_BasePage_ptr_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_f64_282d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const f64 {
        __tree_node_f64_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_f32_d918 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const f32 {
        __tree_node_f32_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_i64_5b45 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const i64 {
        __tree_node_i64_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_isize_503c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const isize {
        __tree_node_isize_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const RuneRange {
        __tree_node_RuneRange_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_i16_f842 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const i16 {
        __tree_node_i16_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_i8_db20 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const i8 {
        __tree_node_i8_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_8b6e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_Constant {
        __tree_node_caf4::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Value {
        __tree_node_40e4::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_b957 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Global_Module {
        __tree_node_8d84::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_d3b5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_CapturedOperation {
        __tree_node_977d::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_da4d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_CanonicalTypeIndex {
        __tree_node_ce73::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_9e97 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_i32 {
        __tree_node___value_type_u32_i32_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_badc {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_UseCounterFeature_i32 {
        __tree_node_dc66::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_f0c6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_MachineRepresentation_i32 {
        __tree_node_1bd3::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Key_Key {
        __tree_node___value_type_Key_Key_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_2fb6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_ShuffleKey_6bb4 {
        __tree_node_3c58::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_u8_7503 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u8 {
        __tree_node_u8_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_u64_2eff {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u64 {
        __tree_node_u64_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_usize_1501 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const usize {
        __tree_node_usize_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_u16_46ca {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const u16 {
        __tree_node_u16_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_Tagged_Smi_9902 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Tagged_Smi {
        __tree_node_Tagged_Smi_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_OpIndex_202a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const OpIndex {
        __tree_node_OpIndex_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const RuneRange {
        pointer_traits_const_RuneRange_ptr::pointer_to(__tree_node_RuneRange_void_ptr::__get_value(Self::__get_np(
            this,
        )))
    }
}

impl __tree_const_iterator_BasePage_ptr_d6b5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_f64_282d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_f32_d918 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_i64_5b45 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_isize_503c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_i16_f842 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_i8_db20 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_b957 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_da4d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_badc {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_f0c6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_u8_7503 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_u64_2eff {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_usize_1501 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_u16_46ca {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_Tagged_Smi_9902 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_OpIndex_202a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_i32_50d3 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_usize_1501 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_u64_2eff_ref(
    __x: __tree_const_iterator_u64_2eff,
    __y: __tree_const_iterator_u64_2eff,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_5a1a_ref(
    __x: __tree_const_iterator_5a1a,
    __y: __tree_const_iterator_5a1a,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_badc_ref(
    __x: __tree_const_iterator_badc,
    __y: __tree_const_iterator_badc,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_f0c6_ref(
    __x: __tree_const_iterator_f0c6,
    __y: __tree_const_iterator_f0c6,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_f64_282d_ref(
    __x: __tree_const_iterator_f64_282d,
    __y: __tree_const_iterator_f64_282d,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_9e97_ref(
    __x: __tree_const_iterator_9e97,
    __y: __tree_const_iterator_9e97,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_e4f5_ref(
    __x: __tree_const_iterator_e4f5,
    __y: __tree_const_iterator_e4f5,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_62c7_ref(
    __x: __tree_const_iterator_62c7,
    __y: __tree_const_iterator_62c7,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_u16_46ca_ref(
    __x: __tree_const_iterator_u16_46ca,
    __y: __tree_const_iterator_u16_46ca,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_i16_f842_ref(
    __x: __tree_const_iterator_i16_f842,
    __y: __tree_const_iterator_i16_f842,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_RuneRange_47c9_ref(
    __x: __tree_const_iterator_RuneRange_47c9,
    __y: __tree_const_iterator_RuneRange_47c9,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_u8_7503_ref(
    __x: __tree_const_iterator_u8_7503,
    __y: __tree_const_iterator_u8_7503,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_i64_5b45_ref(
    __x: __tree_const_iterator_i64_5b45,
    __y: __tree_const_iterator_i64_5b45,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_8b6e_ref(
    __x: __tree_const_iterator_8b6e,
    __y: __tree_const_iterator_8b6e,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_9ef8_ref(
    __x: __tree_const_iterator_9ef8,
    __y: __tree_const_iterator_9ef8,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_f32_d918_ref(
    __x: __tree_const_iterator_f32_d918,
    __y: __tree_const_iterator_f32_d918,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_17de_ref(
    __x: __tree_const_iterator_17de,
    __y: __tree_const_iterator_17de,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_BasePage_ptr_d6b5_ref(
    __x: __tree_const_iterator_BasePage_ptr_d6b5,
    __y: __tree_const_iterator_BasePage_ptr_d6b5,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_6732_ref(
    __x: __tree_const_iterator_6732,
    __y: __tree_const_iterator_6732,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_b957_ref(
    __x: __tree_const_iterator_b957,
    __y: __tree_const_iterator_b957,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_isize_503c_ref(
    __x: __tree_const_iterator_isize_503c,
    __y: __tree_const_iterator_isize_503c,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_da4d_ref(
    __x: __tree_const_iterator_da4d,
    __y: __tree_const_iterator_da4d,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_i8_db20_ref(
    __x: __tree_const_iterator_i8_db20,
    __y: __tree_const_iterator_i8_db20,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_OpIndex_202a_ref(
    __x: __tree_const_iterator_OpIndex_202a,
    __y: __tree_const_iterator_OpIndex_202a,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_Tagged_Smi_9902_ref(
    __x: __tree_const_iterator_Tagged_Smi_9902,
    __y: __tree_const_iterator_Tagged_Smi_9902,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_u64_2eff_ref(
    __x: __tree_const_iterator_u64_2eff,
    __y: __tree_const_iterator_u64_2eff,
) -> bool {
    !op_eq___tree_const_iterator_u64_2eff_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_badc_ref(
    __x: __tree_const_iterator_badc,
    __y: __tree_const_iterator_badc,
) -> bool {
    !op_eq___tree_const_iterator_badc_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_f0c6_ref(
    __x: __tree_const_iterator_f0c6,
    __y: __tree_const_iterator_f0c6,
) -> bool {
    !op_eq___tree_const_iterator_f0c6_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_f64_282d_ref(
    __x: __tree_const_iterator_f64_282d,
    __y: __tree_const_iterator_f64_282d,
) -> bool {
    !op_eq___tree_const_iterator_f64_282d_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_9e97_ref(
    __x: __tree_const_iterator_9e97,
    __y: __tree_const_iterator_9e97,
) -> bool {
    !op_eq___tree_const_iterator_9e97_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_e4f5_ref(
    __x: __tree_const_iterator_e4f5,
    __y: __tree_const_iterator_e4f5,
) -> bool {
    !op_eq___tree_const_iterator_e4f5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_62c7_ref(
    __x: __tree_const_iterator_62c7,
    __y: __tree_const_iterator_62c7,
) -> bool {
    !op_eq___tree_const_iterator_62c7_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_u16_46ca_ref(
    __x: __tree_const_iterator_u16_46ca,
    __y: __tree_const_iterator_u16_46ca,
) -> bool {
    !op_eq___tree_const_iterator_u16_46ca_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_i16_f842_ref(
    __x: __tree_const_iterator_i16_f842,
    __y: __tree_const_iterator_i16_f842,
) -> bool {
    !op_eq___tree_const_iterator_i16_f842_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_RuneRange_47c9_ref(
    __x: __tree_const_iterator_RuneRange_47c9,
    __y: __tree_const_iterator_RuneRange_47c9,
) -> bool {
    !op_eq___tree_const_iterator_RuneRange_47c9_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_u8_7503_ref(
    __x: __tree_const_iterator_u8_7503,
    __y: __tree_const_iterator_u8_7503,
) -> bool {
    !op_eq___tree_const_iterator_u8_7503_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_i64_5b45_ref(
    __x: __tree_const_iterator_i64_5b45,
    __y: __tree_const_iterator_i64_5b45,
) -> bool {
    !op_eq___tree_const_iterator_i64_5b45_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_9ef8_ref(
    __x: __tree_const_iterator_9ef8,
    __y: __tree_const_iterator_9ef8,
) -> bool {
    !op_eq___tree_const_iterator_9ef8_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_f32_d918_ref(
    __x: __tree_const_iterator_f32_d918,
    __y: __tree_const_iterator_f32_d918,
) -> bool {
    !op_eq___tree_const_iterator_f32_d918_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_17de_ref(
    __x: __tree_const_iterator_17de,
    __y: __tree_const_iterator_17de,
) -> bool {
    !op_eq___tree_const_iterator_17de_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_BasePage_ptr_d6b5_ref(
    __x: __tree_const_iterator_BasePage_ptr_d6b5,
    __y: __tree_const_iterator_BasePage_ptr_d6b5,
) -> bool {
    !op_eq___tree_const_iterator_BasePage_ptr_d6b5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_6732_ref(
    __x: __tree_const_iterator_6732,
    __y: __tree_const_iterator_6732,
) -> bool {
    !op_eq___tree_const_iterator_6732_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_b957_ref(
    __x: __tree_const_iterator_b957,
    __y: __tree_const_iterator_b957,
) -> bool {
    !op_eq___tree_const_iterator_b957_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_isize_503c_ref(
    __x: __tree_const_iterator_isize_503c,
    __y: __tree_const_iterator_isize_503c,
) -> bool {
    !op_eq___tree_const_iterator_isize_503c_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_da4d_ref(
    __x: __tree_const_iterator_da4d,
    __y: __tree_const_iterator_da4d,
) -> bool {
    !op_eq___tree_const_iterator_da4d_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_i8_db20_ref(
    __x: __tree_const_iterator_i8_db20,
    __y: __tree_const_iterator_i8_db20,
) -> bool {
    !op_eq___tree_const_iterator_i8_db20_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_OpIndex_202a_ref(
    __x: __tree_const_iterator_OpIndex_202a,
    __y: __tree_const_iterator_OpIndex_202a,
) -> bool {
    !op_eq___tree_const_iterator_OpIndex_202a_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_Tagged_Smi_9902_ref(
    __x: __tree_const_iterator_Tagged_Smi_9902,
    __y: __tree_const_iterator_Tagged_Smi_9902,
) -> bool {
    !op_eq___tree_const_iterator_Tagged_Smi_9902_ref(__x, __y)
}

impl __tree_const_iterator_i32_50d3 {
    #[inline]
    pub unsafe fn new___tree_node_i32_void_ptr_ptr(__p: *mut __tree_node_i32_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_93c2(__p) }
    }
}

impl __tree_const_iterator_ff28 {
    #[inline]
    pub unsafe fn new___tree_node_a337_ptr(__p: *mut __tree_node_a337) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_ed88(__p) }
    }
}

impl __tree_const_iterator_5da7 {
    #[inline]
    pub unsafe fn new___tree_node___value_type_i32_i32_void_ptr_ptr(
        __p: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_f246(__p) }
    }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn new___tree_node___value_type_i32_u32_void_ptr_ptr(
        __p: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_9f04(__p) }
    }
}

impl __tree_const_iterator_8b6e {
    #[inline]
    pub unsafe fn new___tree_node_caf4_ptr(__p: *mut __tree_node_caf4) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_45f4(__p) }
    }
}

impl __tree_const_iterator_d3b5 {
    #[inline]
    pub unsafe fn new___tree_node_977d_ptr(__p: *mut __tree_node_977d) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_b516(__p) }
    }
}

impl __tree_const_iterator_9e97 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_u32_i32_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_5da7(__p) }
    }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn new___tree_node___value_type_Key_Key_void_ptr_ptr(
        __p: *mut __tree_node___value_type_Key_Key_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_532d(__p) }
    }
}

impl __tree_const_iterator_OpIndex_202a {
    #[inline]
    pub unsafe fn new___tree_node_OpIndex_void_ptr_ptr(__p: *mut __tree_node_OpIndex_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_4428(__p) }
    }
}

impl __tree_const_iterator_8b6e {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_b957 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_d3b5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_da4d {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_9e97 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_badc {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_f0c6 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_usize_1501 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_OpIndex_202a {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_9ef8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_e37d {
        __static_fancy_pointer_cast_d8c7((*this).__ptr_)
    }
}

impl __tree_const_iterator_e4f5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_2327 {
        __static_fancy_pointer_cast_e4f6((*this).__ptr_)
    }
}

impl __tree_const_iterator_62c7 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
        __static_fancy_pointer_cast_5d2d((*this).__ptr_)
    }
}

impl __tree_const_iterator_BasePage_ptr_d6b5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_BasePage_ptr_void_ptr {
        __static_fancy_pointer_cast_f973((*this).__ptr_)
    }
}

impl __tree_const_iterator_f64_282d {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_f64_void_ptr {
        __static_fancy_pointer_cast_d166((*this).__ptr_)
    }
}

impl __tree_const_iterator_f32_d918 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_f32_void_ptr {
        __static_fancy_pointer_cast_f9f8((*this).__ptr_)
    }
}

impl __tree_const_iterator_i64_5b45 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_i64_void_ptr {
        __static_fancy_pointer_cast_7cdd((*this).__ptr_)
    }
}

impl __tree_const_iterator_isize_503c {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_isize_void_ptr {
        __static_fancy_pointer_cast_8088((*this).__ptr_)
    }
}

impl __tree_const_iterator_RuneRange_47c9 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_RuneRange_void_ptr {
        __static_fancy_pointer_cast_a3eb((*this).__ptr_)
    }
}

impl __tree_const_iterator_i16_f842 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_i16_void_ptr {
        __static_fancy_pointer_cast_aa16((*this).__ptr_)
    }
}

impl __tree_const_iterator_i8_db20 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_i8_void_ptr {
        __static_fancy_pointer_cast_8508((*this).__ptr_)
    }
}

impl __tree_const_iterator_f7b5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d46e {
        __static_fancy_pointer_cast_5508((*this).__ptr_)
    }
}

impl __tree_const_iterator_b51b {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_24d6 {
        __static_fancy_pointer_cast_c4df((*this).__ptr_)
    }
}

impl __tree_const_iterator_8b6e {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_caf4 {
        __static_fancy_pointer_cast_564c((*this).__ptr_)
    }
}

impl __tree_const_iterator_6732 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_40e4 {
        __static_fancy_pointer_cast_8fe1((*this).__ptr_)
    }
}

impl __tree_const_iterator_b957 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8d84 {
        __static_fancy_pointer_cast_50f8((*this).__ptr_)
    }
}

impl __tree_const_iterator_d3b5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_977d {
        __static_fancy_pointer_cast_222d((*this).__ptr_)
    }
}

impl __tree_const_iterator_da4d {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ce73 {
        __static_fancy_pointer_cast_51f3((*this).__ptr_)
    }
}

impl __tree_const_iterator_9e97 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        __static_fancy_pointer_cast_dc59((*this).__ptr_)
    }
}

impl __tree_const_iterator_badc {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_dc66 {
        __static_fancy_pointer_cast_8893((*this).__ptr_)
    }
}

impl __tree_const_iterator_f0c6 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1bd3 {
        __static_fancy_pointer_cast_f400((*this).__ptr_)
    }
}

impl __tree_const_iterator_17de {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        __static_fancy_pointer_cast_b911((*this).__ptr_)
    }
}

impl __tree_const_iterator_2fb6 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_3c58 {
        __static_fancy_pointer_cast_a2ad((*this).__ptr_)
    }
}

impl __tree_const_iterator_u8_7503 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_u8_void_ptr {
        __static_fancy_pointer_cast_da52((*this).__ptr_)
    }
}

impl __tree_const_iterator_u64_2eff {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_u64_void_ptr {
        __static_fancy_pointer_cast_b3ac((*this).__ptr_)
    }
}

impl __tree_const_iterator_usize_1501 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_usize_void_ptr {
        __static_fancy_pointer_cast_21be((*this).__ptr_)
    }
}

impl __tree_const_iterator_u16_46ca {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_u16_void_ptr {
        __static_fancy_pointer_cast_0fe2((*this).__ptr_)
    }
}

impl __tree_const_iterator_Tagged_Smi_9902 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_Tagged_Smi_void_ptr {
        __static_fancy_pointer_cast_d984((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e354 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bb43 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3cda {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_BasePage_ptr_217d {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f64_less_f64_allocator_f64 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f32_less_f32_allocator_f32 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_b11c {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __node_alloc_: RecyclingZoneAllocator___tree_node_i32_void_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i64_less_i64_allocator_i64 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i16_less_i16_allocator_i16 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i8_less_i8_allocator_i8 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5370 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c771 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d0de {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __node_alloc_: ZoneAllocator_5bdf,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5374 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ec7b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a712 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f332 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f6fe {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e98 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2456 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ea3b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_461a {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_eda1 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2a69 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u8_less_u8_allocator_u8 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u64_less_u64_allocator_u64 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_b382 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u16_less_u16_allocator_u16 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_NormalPage_ptr_d5d9 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3934 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Tagged_Smi_480b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8dbe {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Node_ptr_6ee6 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___end_node_f027d(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___end_node_const_fe1d4(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_7a9c { this as *mut allocator_7a9c }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_154b { this as *mut allocator_154b }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_0d14 { this as *mut allocator_0d14 }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1c61 { this as *mut allocator_1c61 }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_f64_void_ptr {
        this as *mut allocator___tree_node_f64_void_ptr
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_f32_void_ptr {
        this as *mut allocator___tree_node_f32_void_ptr
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut RecyclingZoneAllocator___tree_node_i32_void_ptr {
        &raw mut (*this).__node_alloc_
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_i64_void_ptr {
        this as *mut allocator___tree_node_i64_void_ptr
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_isize_void_ptr {
        this as *mut allocator___tree_node_isize_void_ptr
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_RuneRange_void_ptr {
        this as *mut allocator___tree_node_RuneRange_void_ptr
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_i16_void_ptr {
        this as *mut allocator___tree_node_i16_void_ptr
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_i8_void_ptr {
        this as *mut allocator___tree_node_i8_void_ptr
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_d23a { this as *mut allocator_d23a }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut ZoneAllocator_5bdf { &raw mut (*this).__node_alloc_ }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e7c9 { this as *mut allocator_e7c9 }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8295 { this as *mut allocator_8295 }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c204 { this as *mut allocator_c204 }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_0e9e { this as *mut allocator_0e9e }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_856a { this as *mut allocator_856a }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c820 { this as *mut allocator_c820 }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_176d { this as *mut allocator_176d }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3e41 { this as *mut allocator_3e41 }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5891 { this as *mut allocator_5891 }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_f882 { this as *mut allocator_f882 }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_b611f(this: *mut Self) -> *mut allocator_4e6e { this as *mut allocator_4e6e }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_36cd { this as *mut allocator_36cd }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8435 { this as *mut allocator_8435 }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_94d0 { this as *mut allocator_94d0 }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_88eb { this as *mut allocator_88eb }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2c6d { this as *mut allocator_2c6d }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ef4a { this as *mut allocator_ef4a }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_87bb { this as *mut allocator_87bb }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_6e99 { this as *mut allocator_6e99 }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_910e { this as *mut allocator_910e }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_0e19 { this as *mut allocator_0e19 }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e324 { this as *mut allocator_e324 }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_string_void_ptr {
        this as *mut allocator___tree_node_string_void_ptr
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_u8_void_ptr {
        this as *mut allocator___tree_node_u8_void_ptr
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_u64_void_ptr {
        this as *mut allocator___tree_node_u64_void_ptr
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut StrongRootAllocator___tree_node_usize_void_ptr {
        this as *mut StrongRootAllocator___tree_node_usize_void_ptr
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_u16_void_ptr {
        this as *mut allocator___tree_node_u16_void_ptr
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_b59d { this as *mut allocator_b59d }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_b7cd { this as *mut allocator_b7cd }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_Tagged_Smi_void_ptr {
        this as *mut allocator___tree_node_Tagged_Smi_void_ptr
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_570f { this as *mut allocator_570f }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_OpIndex_void_ptr {
        this as *mut allocator___tree_node_OpIndex_void_ptr
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __node_alloc(
        this: *mut Self,
    ) -> *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr {
        this as *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const allocator___tree_node_i32_void_ptr {
        this as *const allocator___tree_node_i32_void_ptr
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const allocator_0e19 { this as *const allocator_0e19 }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr_size_const_000ce(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_AddressRegion_e6d1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_Region_ptr_aff2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_Node_ptr_7bf9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_const_CopyAssignable_ptr {
        this as *mut less_const_CopyAssignable_ptr
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_const_MoveAssignable_ptr {
        this as *mut less_const_MoveAssignable_ptr
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_const_NotAssignable_ptr {
        this as *mut less_const_NotAssignable_ptr
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_BasePage_ptr { this as *mut less_BasePage_ptr }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_f64 { this as *mut less_f64 }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_f32 { this as *mut less_f32 }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_i32 { this as *mut less_i32 }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_i64 { this as *mut less_i64 }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_isize { this as *mut less_isize }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut RuneRangeLess { this as *mut RuneRangeLess }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_i16 { this as *mut less_i16 }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_i8 { this as *mut less_i8 }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_ae81 {
        this as *mut __map_value_compare_i32_ae81
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_pair_const_i32_u32_less_i32 {
        this as *mut __map_value_compare_i32_pair_const_i32_u32_less_i32
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_b421 {
        this as *mut __map_value_compare_i32_b421
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_6246 {
        this as *mut __map_value_compare_i32_6246
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_a580 {
        this as *mut __map_value_compare_i32_a580
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_f508 {
        this as *mut __map_value_compare_i32_f508
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_f113 {
        this as *mut __map_value_compare_string_f113
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_fd27 {
        this as *mut __map_value_compare_string_fd27
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_f17d {
        this as *mut __map_value_compare_string_f17d
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_6397 {
        this as *mut __map_value_compare_string_6397
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_3fd5 {
        this as *mut __map_value_compare_string_3fd5
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_515c {
        this as *mut __map_value_compare_string_515c
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr_value_comp_2a7c4(this: *mut Self) -> *mut __map_value_compare_string_ece2 {
        this as *mut __map_value_compare_string_ece2
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_54a2 {
        this as *mut __map_value_compare_string_54a2
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_usize_60a3 {
        this as *mut __map_value_compare_usize_60a3
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_usize_9fd6 {
        this as *mut __map_value_compare_usize_9fd6
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_CrashKeyId_5619 {
        this as *mut __map_value_compare_CrashKeyId_5619
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_07af { this as *mut __map_value_compare_07af }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_031b { this as *mut __map_value_compare_031b }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_64dd { this as *mut __map_value_compare_64dd }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_1076 { this as *mut __map_value_compare_1076 }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_7acf { this as *mut __map_value_compare_7acf }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_Key_pair_const_Key_Key_less_Key {
        this as *mut __map_value_compare_Key_pair_const_Key_Key_less_Key
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_ShuffleKey_4be5 {
        this as *mut __map_value_compare_ShuffleKey_4be5
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut Prefilter_LengthThenLex { this as *mut Prefilter_LengthThenLex }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_u8 { this as *mut less_u8 }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_u64 { this as *mut less_u64 }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_usize { this as *mut less_usize }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_u16 { this as *mut less_u16 }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_NormalPage_ptr { this as *mut less_NormalPage_ptr }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut PositionTableEntryComparer {
        this as *mut PositionTableEntryComparer
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_Tagged_Smi { this as *mut less_Tagged_Smi }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut CompareOperandModuloType { this as *mut CompareOperandModuloType }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_OpIndex { this as *mut less_OpIndex }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_Node_ptr { this as *mut less_Node_ptr }
}

impl __tree_6cd1 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const less_HeapObjectHeader_ptr {
        this as *const less_HeapObjectHeader_ptr
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const less_i32 { this as *const less_i32 }
}

impl __tree_b5e7 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_c6e9 {
        this as *const __map_value_compare_c6e9
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_i32_pair_const_i32_u32_less_i32 {
        this as *const __map_value_compare_i32_pair_const_i32_u32_less_i32
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_string_ece2 {
        this as *const __map_value_compare_string_ece2
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_u32_pair_const_u32_i32_less_u32 {
        this as *const __map_value_compare_u32_pair_const_u32_i32_less_u32
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_Key_pair_const_Key_Key_less_Key {
        this as *const __map_value_compare_Key_pair_const_Key_Key_less_Key
    }
}

impl __tree_Node_ptr_7bf9 {
    #[inline]
    pub unsafe fn value_comp_const(
        this: *const Self,
    ) -> *const crate::src::copies::lib::__functional::operations::less_Node_ptr {
        this as *const crate::src::copies::lib::__functional::operations::less_Node_ptr
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const less_Node_ptr { this as *const less_Node_ptr }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_e37d {
        __static_fancy_pointer_cast_b5ab((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_2327 {
        __static_fancy_pointer_cast_8e5e((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
        __static_fancy_pointer_cast_88f8((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_BasePage_ptr_void_ptr {
        __static_fancy_pointer_cast_ee0a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_f64_void_ptr {
        __static_fancy_pointer_cast_8d9f((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_f32_void_ptr {
        __static_fancy_pointer_cast_44fe((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_i32_void_ptr {
        __static_fancy_pointer_cast_f4e0((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_i64_void_ptr {
        __static_fancy_pointer_cast_510d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_isize_void_ptr {
        __static_fancy_pointer_cast_9403((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_RuneRange_void_ptr {
        __static_fancy_pointer_cast_1cdb((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_i16_void_ptr {
        __static_fancy_pointer_cast_33b7((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_i8_void_ptr {
        __static_fancy_pointer_cast_6b4c((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_fee5 {
        __static_fancy_pointer_cast_d6f7((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_i32_string_void_ptr {
        __static_fancy_pointer_cast_1a3b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __static_fancy_pointer_cast_2568((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_d46e {
        __static_fancy_pointer_cast_8224((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_24d6 {
        __static_fancy_pointer_cast_2363((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_caf4 {
        __static_fancy_pointer_cast_18a9((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_54d3 {
        __static_fancy_pointer_cast_bed0((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_40e4 {
        __static_fancy_pointer_cast_48d2((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_f348 {
        __static_fancy_pointer_cast_62c3((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_e372 {
        __static_fancy_pointer_cast_4c2b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_7ddf {
        __static_fancy_pointer_cast_f65b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_8d84 {
        __static_fancy_pointer_cast_39e2((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_977d {
        __static_fancy_pointer_cast_c427((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___root_const_33394(this: *const Self) -> *mut __tree_node_c7d7 {
        __static_fancy_pointer_cast_7543((*Self::__Cr___end_node_const_fe1d4(this)).__left_)
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_ce73 {
        __static_fancy_pointer_cast_8b71((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_usize_bool_void_ptr {
        __static_fancy_pointer_cast_3483((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_1750 {
        __static_fancy_pointer_cast_cd30((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_b088 {
        __static_fancy_pointer_cast_bc0f((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_dc66 {
        __static_fancy_pointer_cast_1189((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_1bd3 {
        __static_fancy_pointer_cast_0674((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_0594 {
        __static_fancy_pointer_cast_5d6a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_5996 {
        __static_fancy_pointer_cast_8cd1((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_4573 {
        __static_fancy_pointer_cast_c65e((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        __static_fancy_pointer_cast_e489((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_3c58 {
        __static_fancy_pointer_cast_3fb7((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_string_void_ptr {
        __static_fancy_pointer_cast_3ff5((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_u8_void_ptr {
        __static_fancy_pointer_cast_e205((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_u64_void_ptr {
        __static_fancy_pointer_cast_ba79((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_usize_void_ptr {
        __static_fancy_pointer_cast_c4a7((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_u16_void_ptr {
        __static_fancy_pointer_cast_f300((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_NormalPage_ptr_void_ptr {
        __static_fancy_pointer_cast_368a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_PositionTableEntry_void_ptr {
        __static_fancy_pointer_cast_3116((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_Tagged_Smi_void_ptr {
        __static_fancy_pointer_cast_319b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_InstructionOperand_void_ptr {
        __static_fancy_pointer_cast_1f9d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_OpIndex_void_ptr {
        __static_fancy_pointer_cast_d668((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_Node_ptr_void_ptr {
        __static_fancy_pointer_cast_a003((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___root_ptr_const_9d21c(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__Cr___end_node_const_fe1d4(this)).__left_
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_const_CopyAssignable_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_const_MoveAssignable_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_const_NotAssignable_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_BasePage_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_f64) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_f32) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i64) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_isize) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: RuneRangeLess) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i16) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i8) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_c712) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_ae81) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_b421) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_6246) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_a580) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_f508) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn ctor___map_value_compare_string_f113_ref(this: *mut Self, __comp: __map_value_compare_string_f113) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_fd27) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_f17d) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_6397) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_3fd5) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_515c) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_54a2) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_usize_60a3) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_usize_9fd6) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_CrashKeyId_5619) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_07af) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_031b) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_64dd) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_1076) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_7acf) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn ctor___map_value_compare_Key_pair_const_Key_Key_less_Key_ref(
        this: *mut Self,
        __comp: __map_value_compare_Key_pair_const_Key_Key_less_Key,
    ) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_ShuffleKey_4be5) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: Prefilter_LengthThenLex) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u8) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u64) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u16) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_NormalPage_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: PositionTableEntryComparer) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Tagged_Smi) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: CompareOperandModuloType) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_OpIndex) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Node_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_i32) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__node_alloc_ = RecyclingZoneAllocator___tree_node_i32_void_ptr::new_i32(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: ZoneIntAllocator) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__node_alloc_ = ZoneAllocator___tree_node_i32_void_ptr::new_i32(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: *const StrongRootAllocator_usize) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        _ = StrongRootAllocator___tree_node_usize_void_ptr::new_usize(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: __map_value_compare_i32_pair_const_i32_u32_less_i32,
        __a: ZoneAllocator_pair_const_i32_u32,
    ) {
        (*this).__begin_node_ = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__node_alloc_ = ZoneAllocator_5bdf::new_pair_const_i32_u32(__a);
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __Cr_op_assign___tree_b4ae_ref_273eb(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_22e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d3a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_BasePage_ptr_5387 {
        __tree_iterator_BasePage_ptr_5387::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_f64_cf1f {
        __tree_iterator_f64_cf1f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_f32_0d29 {
        __tree_iterator_f32_0d29::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_i32_4dcd {
        __tree_iterator_i32_4dcd::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_i32_4dcd {
        __tree_iterator_i32_4dcd::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_i64_2685 {
        __tree_iterator_i64_2685::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_isize_eb40 {
        __tree_iterator_isize_eb40::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_RuneRange_33a8 {
        __tree_iterator_RuneRange_33a8::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_i16_fd76 {
        __tree_iterator_i16_fd76::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_i8_f7c6 {
        __tree_iterator_i8_f7c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_730f {
        __tree_iterator_730f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_5447 {
        __tree_iterator_5447::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_94fa {
        __tree_iterator_94fa::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_5292 {
        __tree_iterator_5292::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_03f3 {
        __tree_iterator_03f3::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_0c80 {
        __tree_iterator_0c80::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_5d76 {
        __tree_iterator_5d76::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_42c5 {
        __tree_iterator_42c5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_string_d3f1 {
        __tree_iterator_string_d3f1::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_53ddf(
            (*this).__begin_node_,
        )
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_u8_07f8 {
        __tree_iterator_u8_07f8::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_u64_778a {
        __tree_iterator_u64_778a::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_usize_c8e3 {
        __tree_iterator_usize_c8e3::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_u16_63a2 {
        __tree_iterator_u16_63a2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_Tagged_Smi_4960 {
        __tree_iterator_Tagged_Smi_4960::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_void_ptr_60f7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_void_ptr_6bf1 {
        __tree_iterator_void_ptr_6bf1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_5da7 {
        __tree_const_iterator_5da7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_c4c2 {
        __tree_const_iterator_c4c2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_6732 {
        __tree_const_iterator_6732::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_b957 {
        __tree_const_iterator_b957::new((*this).__begin_node_)
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_da4d {
        __tree_const_iterator_da4d::new((*this).__begin_node_)
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_badc {
        __tree_const_iterator_badc::new((*this).__begin_node_)
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_f0c6 {
        __tree_const_iterator_f0c6::new((*this).__begin_node_)
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_17de {
        __tree_const_iterator_17de::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_a2233(
            (*this).__begin_node_,
        )
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_OpIndex_202a {
        __tree_const_iterator_OpIndex_202a::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_c95c {
        __tree_iterator_c95c::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_669c {
        __tree_iterator_669c::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_fc4b {
        __tree_iterator_fc4b::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_BasePage_ptr_5387 {
        __tree_iterator_BasePage_ptr_5387::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_f64_cf1f {
        __tree_iterator_f64_cf1f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_f32_0d29 {
        __tree_iterator_f32_0d29::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_i32_4dcd {
        __tree_iterator_i32_4dcd::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_i32_4dcd {
        __tree_iterator_i32_4dcd::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_i64_2685 {
        __tree_iterator_i64_2685::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_isize_eb40 {
        __tree_iterator_isize_eb40::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_RuneRange_33a8 {
        __tree_iterator_RuneRange_33a8::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_i16_fd76 {
        __tree_iterator_i16_fd76::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_i8_f7c6 {
        __tree_iterator_i8_f7c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_8063 {
        __tree_iterator_8063::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_5447 {
        __tree_iterator_5447::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_94fa {
        __tree_iterator_94fa::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_00d9 {
        __tree_iterator_00d9::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_5292 {
        __tree_iterator_5292::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_5040 {
        __tree_iterator_5040::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_7924 {
        __tree_iterator_7924::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_9bf2 {
        __tree_iterator_9bf2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_03f3 {
        __tree_iterator_03f3::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_0c80 {
        __tree_iterator_0c80::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_5d76 {
        __tree_iterator_5d76::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_ae44 {
        __tree_iterator_ae44::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a877 {
        __tree_iterator_a877::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_b035 {
        __tree_iterator_b035::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_35ef {
        __tree_iterator_35ef::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_b2cb {
        __tree_iterator_b2cb::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_42c5 {
        __tree_iterator_42c5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_33c5 {
        __tree_iterator_33c5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_string_d3f1 {
        __tree_iterator_string_d3f1::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_53ddf(Self::__end_node(
            this,
        ))
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_u8_07f8 {
        __tree_iterator_u8_07f8::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_u64_778a {
        __tree_iterator_u64_778a::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_u16_63a2 {
        __tree_iterator_u16_63a2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_8062 {
        __tree_iterator_8062::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_Tagged_Smi_4960 {
        __tree_iterator_Tagged_Smi_4960::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_9011 {
        __tree_iterator_9011::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_void_ptr_60f7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_void_ptr_6bf1 {
        __tree_iterator_void_ptr_6bf1::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_i32_50d3 {
        __tree_const_iterator_i32_50d3::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(
            this,
        ))
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_5da7 {
        __tree_const_iterator_5da7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_c4c2 {
        __tree_const_iterator_c4c2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_8b6e {
        __tree_const_iterator_8b6e::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_6732 {
        __tree_const_iterator_6732::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_b957 {
        __tree_const_iterator_b957::new(Self::__end_node_const(this))
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_d3b5 {
        __tree_const_iterator_d3b5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_da4d {
        __tree_const_iterator_da4d::new(Self::__end_node_const(this))
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_9e97 {
        __tree_const_iterator_9e97::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_badc {
        __tree_const_iterator_badc::new(Self::__end_node_const(this))
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_f0c6 {
        __tree_const_iterator_f0c6::new(Self::__end_node_const(this))
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_17de {
        __tree_const_iterator_17de::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_a2233(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_usize_1501 {
        __tree_const_iterator_usize_1501::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(
            this,
        ))
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_OpIndex_202a {
        __tree_const_iterator_OpIndex_202a::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn __emplace_unique_CopyAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const CopyAssignable,
    ) -> pair_83a4 {
        __try_key_extraction_a466(
            __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078 { this_: this },
            __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn __emplace_unique_MoveAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const MoveAssignable,
    ) -> pair_17d8 {
        __try_key_extraction_ce69(
            __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078 { this_: this },
            __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn __emplace_unique_NotAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const NotAssignable,
    ) -> pair_58df {
        __try_key_extraction_ae7d(
            __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078 { this_: this },
            __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn __emplace_unique_BasePage_ptr_ref(this: *mut Self, __args: *const *mut BasePage) -> pair_5888 {
        __try_key_extraction_BasePage_ptr_f04a(
            __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078 { this_: this },
            __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn __emplace_unique_f64_ref(this: *mut Self, __args: *const f64) -> pair_9dbd {
        __try_key_extraction_f64_Lambda_Lambda_f64_ref(
            __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078 { this_: this },
            __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn __emplace_unique_f32_ref(this: *mut Self, __args: *const f32) -> pair_fc8c {
        __try_key_extraction_f32_Lambda_Lambda_f32_ref(
            __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078 { this_: this },
            __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __emplace_unique_i32(this: *mut Self, __args: *mut i32) -> pair_de53 {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_b1915(
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078 { this_: this },
            __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref(this: *mut Self, __args: *const i32) -> pair_de53 {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_61587(
            __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078 { this_: this },
            __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn __emplace_unique_i64_ref(this: *mut Self, __args: *const i64) -> pair_35f9 {
        __try_key_extraction_i64_Lambda_Lambda_i64_ref(
            __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078 { this_: this },
            __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn __emplace_unique_isize_ref(this: *mut Self, __args: *const isize) -> pair_7248 {
        __try_key_extraction_isize_Lambda_Lambda_isize_ref(
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078 { this_: this },
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_isize(this: *mut Self, __args: *mut isize) -> pair_7248 {
        __try_key_extraction_isize_Lambda_Lambda_isize(
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078 { this_: this },
            __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn __emplace_unique_RuneRange_ref(this: *mut Self, __args: *const RuneRange) -> pair_8e9a {
        __try_key_extraction_RuneRange_Lambda_2355(
            __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078 { this_: this },
            __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_RuneRange(this: *mut Self, __args: *mut RuneRange) -> pair_8e9a {
        __try_key_extraction_RuneRange_Lambda_af6b(
            __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078 { this_: this },
            __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn __emplace_unique_i16_ref(this: *mut Self, __args: *const i16) -> pair_bae7 {
        __try_key_extraction_i16_Lambda_Lambda_i16_ref(
            __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078 { this_: this },
            __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __emplace_unique_i8_ref(this: *mut Self, __args: *const i8) -> pair_4865 {
        __try_key_extraction_i8_Lambda_Lambda_i8_ref(
            __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078 { this_: this },
            __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_i32_ref(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_0905(
            __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1a62(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_817a(
            __tree_b4ae___emplace_unique_1a62_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_1a62_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_8a04(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut __Cr_tuple_i32_ref_2c637,
    ) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_52fc(
            __tree_b4ae___emplace_unique_8a04_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_8a04_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_1cb6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut __Cr_tuple_i32_ref_42602,
    ) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_99a6(
            __tree_b4ae___emplace_unique_1cb6_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_1cb6_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_ref_i32(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_Lambda_i32_ref_i32(
            __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_i32(this: *mut Self, __args: *mut pair_const_i32_i32) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_eb12(
            __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078 { this_: this },
            __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_i32_ref_i32_ref_i32_ref_i32_ref_1076_e1dbf(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> pair_d6ca {
        __try_key_extraction_i32_Lambda_c6de(
            __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078 { this_: this },
            __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn __emplace_unique_d65e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_4589 {
        __try_key_extraction_i32_Lambda_2e2f(
            __tree_b927___emplace_unique_d65e_Lambda_1078 { this_: this },
            __tree_b927___emplace_unique_d65e_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_0cba(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> pair_4589 {
        __try_key_extraction_i32_Lambda_1767(
            __tree_b927___emplace_unique_0cba_Lambda_1078 { this_: this },
            __tree_b927___emplace_unique_0cba_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_i32_ref_u32_ref_i32_ref_u32_ref_1076_fc2d6(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const u32,
    ) -> pair_00ad {
        __try_key_extraction_i32_Lambda_df0a(
            __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33 { this_: this },
            __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_01113 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_i32_ref_u32_ref_i32_ref_u32_ref_1076_ac8fe(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
    ) -> pair_00ad {
        __try_key_extraction_i32_Lambda_c772(
            __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b { this_: this },
            __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_98de3 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn __emplace_unique_a656(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_e23f {
        __try_key_extraction_i32_Lambda_8e8d(
            __tree_0a7e___emplace_unique_a656_Lambda_1078 { this_: this },
            __tree_0a7e___emplace_unique_a656_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_MoveOnlyType_i32(
        this: *mut Self,
        __args: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> pair_e23f {
        __try_key_extraction_i32_Lambda_331e(
            __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078 { this_: this },
            __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn __emplace_unique_6ff2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_562a {
        __try_key_extraction_i32_Lambda_e7c4(
            __tree_5374___emplace_unique_6ff2_Lambda_1078 { this_: this },
            __tree_5374___emplace_unique_6ff2_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_Constant(this: *mut Self, __args: *mut pair_i32_Constant) -> pair_d4c4 {
        __try_key_extraction_i32_Lambda_3a27(
            __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078 { this_: this },
            __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn __emplace_unique_5c52(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_d6c9 {
        __try_key_extraction_i32_Lambda_71a1(
            __tree_7d21___emplace_unique_5c52_Lambda_1078 { this_: this },
            __tree_7d21___emplace_unique_5c52_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_i32_Block_ptr(
        this: *mut Self,
        __args: *mut pair_const_i32_Block_ptr,
    ) -> pair_d6c9 {
        __try_key_extraction_i32_Lambda_0fb2(
            __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078 { this_: this },
            __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __emplace_unique_pair_string_Value(this: *mut Self, __args: *mut pair_string_Value) -> pair_4d57 {
        __try_key_extraction_string_Lambda_1745(
            __tree_adff___emplace_unique_pair_string_Value_Lambda_1078 { this_: this },
            __tree_adff___emplace_unique_pair_string_Value_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_dd3b {
    #[inline]
    pub unsafe fn __emplace_unique_2381(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_fbf1 {
        __try_key_extraction_string_Lambda_697c(
            __tree_dd3b___emplace_unique_2381_Lambda_1078 { this_: this },
            __tree_dd3b___emplace_unique_2381_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> pair_fbf1 {
        __try_key_extraction_string_Lambda_ecb6(
            __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078 { this_: this },
            __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn __emplace_unique_0b93(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_6bc6 {
        __try_key_extraction_string_Lambda_c816(
            __tree_a712___emplace_unique_0b93_Lambda_1078 { this_: this },
            __tree_a712___emplace_unique_0b93_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn __emplace_unique_9422(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_c9ff {
        __try_key_extraction_string_Lambda_c114(
            __tree_f332___emplace_unique_9422_Lambda_1078 { this_: this },
            __tree_f332___emplace_unique_9422_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair_e928 {
        __try_key_extraction_string_Lambda_d307(
            __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078 { this_: this },
            __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Global_Module,
    ) -> pair_693d {
        __try_key_extraction_string_Lambda_e0cd(
            __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078 { this_: this },
            __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __emplace_unique_7945(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_20da {
        __try_key_extraction_string_Lambda_8728(
            __tree_e42e___emplace_unique_7945_Lambda_1078 { this_: this },
            __tree_e42e___emplace_unique_7945_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_b86e(
        this: *mut Self,
        __args: *mut pair_const_string_CapturedOperation,
    ) -> pair_20da {
        __try_key_extraction_string_Lambda_c857(
            __tree_e42e___emplace_unique_b86e_Lambda_1078 { this_: this },
            __tree_e42e___emplace_unique_b86e_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __emplace_unique_e345(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_2a40 {
        __try_key_extraction_string_Lambda_4423(
            __tree_5310___emplace_unique_e345_Lambda_1078 { this_: this },
            __tree_5310___emplace_unique_e345_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_string_CanonicalTypeIndex(
        this: *mut Self,
        __args: *mut pair_string_CanonicalTypeIndex,
    ) -> pair_715f {
        __try_key_extraction_string_Lambda_dbf5(
            __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078 { this_: this },
            __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_dc5d {
    #[inline]
    pub unsafe fn __emplace_unique_fca6(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_3: *mut tuple,
    ) -> pair_c924 {
        __try_key_extraction_u32_Lambda_e30d(
            __tree_dc5d___emplace_unique_fca6_Lambda_1078 { this_: this },
            __tree_dc5d___emplace_unique_fca6_Lambda_1090 { this_: this },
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
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_usize_ref,
        __args_3: *mut tuple,
    ) -> pair_39a9 {
        __try_key_extraction_usize_Lambda_8056(
            __tree_cd45___emplace_unique_7b15_Lambda_1078 { this_: this },
            __tree_cd45___emplace_unique_7b15_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_09e0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_70780,
        __args_3: *mut tuple,
    ) -> pair_39a9 {
        __try_key_extraction_usize_Lambda_8c02(
            __tree_cd45___emplace_unique_09e0_Lambda_1078 { this_: this },
            __tree_cd45___emplace_unique_09e0_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn __emplace_unique_e714(
        this: *mut Self,
        __args: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> pair_7709 {
        __try_key_extraction_usize_Lambda_76ef(
            __tree_36c3___emplace_unique_e714_Lambda_1078 { this_: this },
            __tree_36c3___emplace_unique_e714_Lambda_1090 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType_usize,
    ) -> pair_7709 {
        __try_key_extraction_usize_Lambda_7bb9(
            __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078 { this_: this },
            __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn __emplace_unique_49ca(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_UseCounterFeature_ref,
        __args_3: *mut tuple,
    ) -> pair_d47a {
        __try_key_extraction_311d(
            __tree_461a___emplace_unique_49ca_Lambda_1078 { this_: this },
            __tree_461a___emplace_unique_49ca_Lambda_1090 { this_: this },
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
    ) -> pair_8b38 {
        __try_key_extraction_abd0(
            __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078 { this_: this },
            __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn __emplace_unique_c107(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_MachineRepresentation_ref,
        __args_3: *mut tuple,
    ) -> pair_d25f {
        __try_key_extraction_523d(
            __tree_c869___emplace_unique_c107_Lambda_1078 { this_: this },
            __tree_c869___emplace_unique_c107_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_4cf5(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_AllocatedOperand,
    ) -> pair_d25f {
        __try_key_extraction_9780(
            __tree_c869___emplace_unique_4cf5_Lambda_1078 { this_: this },
            __tree_c869___emplace_unique_4cf5_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn __emplace_unique_e76a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_MachineRepresentation_ref,
        __args_3: *mut tuple,
    ) -> pair_9a0b {
        __try_key_extraction_bb3d(
            __tree_8ae9___emplace_unique_e76a_Lambda_1078 { this_: this },
            __tree_8ae9___emplace_unique_e76a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_61b6(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_ConstantOperand,
    ) -> pair_9a0b {
        __try_key_extraction_a9a6(
            __tree_8ae9___emplace_unique_61b6_Lambda_1078 { this_: this },
            __tree_8ae9___emplace_unique_61b6_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn __emplace_unique_963e(this: *mut Self, __args: *mut pair_998d) -> pair_91cd {
        __try_key_extraction_6f8d(
            __tree_eda1___emplace_unique_963e_Lambda_1078 { this_: this },
            __tree_eda1___emplace_unique_963e_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __emplace_unique_a716(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_Key_ref,
        __args_3: *mut tuple,
    ) -> pair_1d2b {
        __try_key_extraction_Key_Lambda_83ab(
            __tree_2a69___emplace_unique_a716_Lambda_1078 { this_: this },
            __tree_2a69___emplace_unique_a716_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __emplace_unique_3ea4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_ShuffleKey_ref,
        __args_3: *mut tuple,
    ) -> pair_adc8 {
        __try_key_extraction_ShuffleKey_4a5a(
            __tree_b22f___emplace_unique_3ea4_Lambda_1078 { this_: this },
            __tree_b22f___emplace_unique_3ea4_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __emplace_unique_string(this: *mut Self, __args: *mut string) -> pair_44d5 {
        __try_key_extraction_string_Lambda_Lambda_string(
            __tree_string_0721___emplace_unique_string_Lambda_1078 { this_: this },
            __tree_string_0721___emplace_unique_string_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ref(this: *mut Self, __args: *const u8) -> pair_d9e5 {
        __try_key_extraction_u8_Lambda_Lambda_u8_ref(
            __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 { this_: this },
            __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32(this: *mut Self, __args: *mut u32) -> pair_7414 {
        __try_key_extraction_u32_Lambda_Lambda_u32(
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078 { this_: this },
            __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn __emplace_unique_u64_ref(this: *mut Self, __args: *const u64) -> pair_1b60 {
        __try_key_extraction_u64_Lambda_Lambda_u64_ref(
            __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078 { this_: this },
            __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __emplace_unique_usize(this: *mut Self, __args: *mut usize) -> pair_9877 {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_7f528(
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078 { this_: this },
            __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn __emplace_unique_usize(this: *mut Self, __args: *mut usize) -> pair_9877 {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_Lambda_Lambda_usize_ref_106_d3aab(
            __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078 { this_: this },
            __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __emplace_unique_u16_ref(this: *mut Self, __args: *const u16) -> pair_64f5 {
        __try_key_extraction_u16_Lambda_Lambda_u16_ref(
            __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078 { this_: this },
            __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn __emplace_unique_NormalPage_ptr(this: *mut Self, __args: *mut *mut NormalPage) -> pair_1af8 {
        __try_key_extraction_NormalPage_ptr_fa6c(
            __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078 { this_: this },
            __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn __emplace_unique_Tagged_Smi(this: *mut Self, __args: *mut Tagged_Smi) -> pair_120e {
        __try_key_extraction_Tagged_Smi_afeb(
            __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078 { this_: this },
            __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn __emplace_unique_InstructionOperand_ref(
        this: *mut Self,
        __args: *const InstructionOperand,
    ) -> pair_5285 {
        __try_key_extraction_2978(
            __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078 { this_: this },
            __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __emplace_unique_OpIndex_ref(this: *mut Self, __args: *const OpIndex) -> pair_3a48 {
        __try_key_extraction_OpIndex_Lambda_d9f6(
            __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078 { this_: this },
            __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn __emplace_unique_Node_ptr_ref(this: *mut Self, __args: *const *mut Node) -> pair_eff8 {
        __try_key_extraction_Node_ptr_Lambda_a1c0(
            __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078 { this_: this },
            __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_void_ptr_60f7 {
    #[inline]
    pub unsafe fn __emplace_unique_void_ptr(this: *mut Self, __args: *mut *mut rt::c_void) -> pair_c44d {
        __try_key_extraction_void_ptr_Lambda_Lambda_void_ptr(
            __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078 { this_: this },
            __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078 {
    pub this_: *mut __tree_0a7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e___emplace_unique_a656_Lambda_1078 {
    pub this_: *mut __tree_0a7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_e345_Lambda_1078 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_bb43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078 {
    pub this_: *mut __tree_OpIndex_6ba4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078 {
    pub this_: *mut __tree_Tagged_Smi_480b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_461a___emplace_unique_49ca_Lambda_1078 {
    pub this_: *mut __tree_461a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078 {
    pub this_: *mut __tree_6390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_2381_Lambda_1078 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078 {
    pub this_: *mut __tree_NormalPage_ptr_d5d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078 {
    pub this_: *mut __tree_5dee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a712___emplace_unique_0b93_Lambda_1078 {
    pub this_: *mut __tree_a712,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2a69___emplace_unique_a716_Lambda_1078 {
    pub this_: *mut __tree_2a69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078 {
    pub this_: *mut __tree_u64_less_u64_allocator_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078 {
    pub this_: *mut __tree_2456,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45___emplace_unique_09e0_Lambda_1078 {
    pub this_: *mut __tree_cd45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45___emplace_unique_7b15_Lambda_1078 {
    pub this_: *mut __tree_cd45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078 {
    pub this_: *mut __tree_i16_less_i16_allocator_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 {
    pub this_: *mut __tree_u8_less_u8_allocator_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078 {
    pub this_: *mut __tree_0e98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869___emplace_unique_c107_Lambda_1078 {
    pub this_: *mut __tree_c869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869___emplace_unique_4cf5_Lambda_1078 {
    pub this_: *mut __tree_c869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078 {
    pub this_: *mut __tree_RuneRange_8d85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078 {
    pub this_: *mut __tree_RuneRange_8d85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff___emplace_unique_pair_string_Value_Lambda_1078 {
    pub this_: *mut __tree_adff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078 {
    pub this_: *mut __tree_i8_less_i8_allocator_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078 {
    pub this_: *mut __tree_36c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3___emplace_unique_e714_Lambda_1078 {
    pub this_: *mut __tree_36c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721___emplace_unique_string_Lambda_1078 {
    pub this_: *mut __tree_string_0721,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f___emplace_unique_3ea4_Lambda_1078 {
    pub this_: *mut __tree_b22f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078 {
    pub this_: *mut __tree_8dbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_8a04_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_1cb6_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_1a62_Lambda_1078 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_Node_ptr_6ee6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078 {
    pub this_: *mut __tree_i64_less_i64_allocator_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078 {
    pub this_: *mut __tree_i32_less_i32_b11c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_3cda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_e354,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078 {
    pub this_: *mut __tree_BasePage_ptr_217d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078 {
    pub this_: *mut __tree_f64_less_f64_allocator_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078 {
    pub this_: *mut __tree_u32_less_u32_allocator_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078 {
    pub this_: *mut __tree_usize_less_usize_allocator_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e___emplace_unique_7945_Lambda_1078 {
    pub this_: *mut __tree_e42e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e___emplace_unique_b86e_Lambda_1078 {
    pub this_: *mut __tree_e42e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dc5d___emplace_unique_fca6_Lambda_1078 {
    pub this_: *mut __tree_dc5d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9___emplace_unique_e76a_Lambda_1078 {
    pub this_: *mut __tree_8ae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9___emplace_unique_61b6_Lambda_1078 {
    pub this_: *mut __tree_8ae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078 {
    pub this_: *mut __tree_u16_less_u16_allocator_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f332___emplace_unique_9422_Lambda_1078 {
    pub this_: *mut __tree_f332,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21___emplace_unique_5c52_Lambda_1078 {
    pub this_: *mut __tree_7d21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078 {
    pub this_: *mut __tree_7d21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078 {
    pub this_: *mut __tree_void_ptr_60f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_eda1___emplace_unique_963e_Lambda_1078 {
    pub this_: *mut __tree_eda1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078 {
    pub this_: *mut __tree_usize_less_usize_b382,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078 {
    pub this_: *mut __tree_f6fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5374___emplace_unique_6ff2_Lambda_1078 {
    pub this_: *mut __tree_5374,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927___emplace_unique_d65e_Lambda_1078 {
    pub this_: *mut __tree_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927___emplace_unique_0cba_Lambda_1078 {
    pub this_: *mut __tree_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078 {
    pub this_: *mut __tree_ec7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078 {
    pub this_: *mut __tree_isize_less_isize_allocator_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078 {
    pub this_: *mut __tree_isize_less_isize_allocator_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078 {
    pub this_: *mut __tree_f32_less_f32_allocator_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b {
    pub this_: *mut __tree_d0de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33 {
    pub this_: *mut __tree_d0de,
}

impl __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const CopyAssignable,
        __args2: *const *const CopyAssignable,
    ) -> pair_83a4 {
        let mut parts = __tree_e354::__find_equal_const_CopyAssignable_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_b5ab(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e354::__construct_node_CopyAssignable_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_e354::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9ed6(unique_ptr_c5d8::get(&raw const h)),
            );
            r = unique_ptr_c5d8::release(&raw mut h);
            inserted = true;
        }
        pair_83a4::new_5b07(__tree_iterator_c95c::new(r), inserted)
    }
}

impl __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const MoveAssignable,
        __args2: *const *const MoveAssignable,
    ) -> pair_17d8 {
        let mut parts = __tree_bb43::__find_equal_const_MoveAssignable_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8e5e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_bb43::__construct_node_MoveAssignable_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_bb43::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b91f(unique_ptr_63f3::get(&raw const h)),
            );
            r = unique_ptr_63f3::release(&raw mut h);
            inserted = true;
        }
        pair_17d8::new_4c7d(__tree_iterator_669c::new(r), inserted)
    }
}

impl __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const NotAssignable,
        __args2: *const *const NotAssignable,
    ) -> pair_58df {
        let mut parts = __tree_3cda::__find_equal_const_NotAssignable_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_88f8(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_3cda::__construct_node_NotAssignable_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_3cda::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_2a18(unique_ptr_f47b::get(&raw const h)),
            );
            r = unique_ptr_f47b::release(&raw mut h);
            inserted = true;
        }
        pair_58df::new_d3ec(__tree_iterator_fc4b::new(r), inserted)
    }
}

impl __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut BasePage, __args2: *const *mut BasePage) -> pair_5888 {
        let mut parts = __tree_BasePage_ptr_217d::__find_equal_BasePage_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ee0a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_BasePage_ptr_217d::__construct_node_BasePage_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_BasePage_ptr_217d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_87dd(unique_ptr_6edf::get(&raw const h)),
            );
            r = unique_ptr_6edf::release(&raw mut h);
            inserted = true;
        }
        pair_5888::new_0e8b(__tree_iterator_BasePage_ptr_5387::new(r), inserted)
    }
}

impl __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const f64, __args2: *const f64) -> pair_9dbd {
        let mut parts = __tree_f64_less_f64_allocator_f64::__find_equal_f64((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8d9f(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_f64_less_f64_allocator_f64::__construct_node_f64_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_f64_less_f64_allocator_f64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a1c0(unique_ptr_d316::get(&raw const h)),
            );
            r = unique_ptr_d316::release(&raw mut h);
            inserted = true;
        }
        pair_9dbd::new_c277(__tree_iterator_f64_cf1f::new(r), inserted)
    }
}

impl __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const f32, __args2: *const f32) -> pair_fc8c {
        let mut parts = __tree_f32_less_f32_allocator_f32::__find_equal_f32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_44fe(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_f32_less_f32_allocator_f32::__construct_node_f32_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_f32_less_f32_allocator_f32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_ee33(unique_ptr_3676::get(&raw const h)),
            );
            r = unique_ptr_3676::release(&raw mut h);
            inserted = true;
        }
        pair_fc8c::new_a73f(__tree_iterator_f32_0d29::new(r), inserted)
    }
}

impl __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut i32) -> pair_de53 {
        let mut parts = __tree_i32_less_i32_allocator_i32::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f4e0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i32_less_i32_allocator_i32::__construct_node_i32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_34f4(unique_ptr_8cd4::get(&raw const h)),
            );
            r = unique_ptr_8cd4::release(&raw mut h);
            inserted = true;
        }
        pair_de53::new_987c(__tree_iterator_i32_4dcd::new(r), inserted)
    }
}

impl __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const i32) -> pair_de53 {
        let mut parts = __tree_i32_less_i32_b11c::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f4e0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i32_less_i32_b11c::__construct_node_i32_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i32_less_i32_b11c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_34f4(unique_ptr_5aa9::get(&raw const h)),
            );
            r = unique_ptr_5aa9::release(&raw mut h);
            inserted = true;
        }
        pair_de53::new_987c(__tree_iterator_i32_4dcd::new(r), inserted)
    }
}

impl __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i64, __args2: *const i64) -> pair_35f9 {
        let mut parts = __tree_i64_less_i64_allocator_i64::__find_equal_i64((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_510d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i64_less_i64_allocator_i64::__construct_node_i64_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i64_less_i64_allocator_i64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3672(unique_ptr_01a6::get(&raw const h)),
            );
            r = unique_ptr_01a6::release(&raw mut h);
            inserted = true;
        }
        pair_35f9::new_1689(__tree_iterator_i64_2685::new(r), inserted)
    }
}

impl __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const isize, __args2: *const isize) -> pair_7248 {
        let mut parts = __tree_isize_less_isize_allocator_isize::__find_equal_isize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_9403(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_isize_less_isize_allocator_isize::__construct_node_isize_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_isize_less_isize_allocator_isize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_14e9(unique_ptr_f89a::get(&raw const h)),
            );
            r = unique_ptr_f89a::release(&raw mut h);
            inserted = true;
        }
        pair_7248::new_83a7(__tree_iterator_isize_eb40::new(r), inserted)
    }
}

impl __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const isize, __args2: *mut isize) -> pair_7248 {
        let mut parts = __tree_isize_less_isize_allocator_isize::__find_equal_isize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_9403(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_isize_less_isize_allocator_isize::__construct_node_isize((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_isize_less_isize_allocator_isize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_14e9(unique_ptr_f89a::get(&raw const h)),
            );
            r = unique_ptr_f89a::release(&raw mut h);
            inserted = true;
        }
        pair_7248::new_83a7(__tree_iterator_isize_eb40::new(r), inserted)
    }
}

impl __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const RuneRange, __args2: *const RuneRange) -> pair_8e9a {
        let mut parts = __tree_RuneRange_8d85::__find_equal_RuneRange((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1cdb(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_RuneRange_8d85::__construct_node_RuneRange_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_RuneRange_8d85::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a299(unique_ptr_34e0::get(&raw const h)),
            );
            r = unique_ptr_34e0::release(&raw mut h);
            inserted = true;
        }
        pair_8e9a::new_22a9(__tree_iterator_RuneRange_33a8::new(r), inserted)
    }
}

impl __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const RuneRange, __args2: *mut RuneRange) -> pair_8e9a {
        let mut parts = __tree_RuneRange_8d85::__find_equal_RuneRange((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1cdb(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_RuneRange_8d85::__construct_node_RuneRange((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_RuneRange_8d85::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a299(unique_ptr_34e0::get(&raw const h)),
            );
            r = unique_ptr_34e0::release(&raw mut h);
            inserted = true;
        }
        pair_8e9a::new_22a9(__tree_iterator_RuneRange_33a8::new(r), inserted)
    }
}

impl __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i16, __args2: *const i16) -> pair_bae7 {
        let mut parts = __tree_i16_less_i16_allocator_i16::__find_equal_i16((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_33b7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i16_less_i16_allocator_i16::__construct_node_i16_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i16_less_i16_allocator_i16::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4dc5(unique_ptr_0702::get(&raw const h)),
            );
            r = unique_ptr_0702::release(&raw mut h);
            inserted = true;
        }
        pair_bae7::new_9502(__tree_iterator_i16_fd76::new(r), inserted)
    }
}

impl __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i8, __args2: *const i8) -> pair_4865 {
        let mut parts = __tree_i8_less_i8_allocator_i8::__find_equal_i8((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_6b4c(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i8_less_i8_allocator_i8::__construct_node_i8_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i8_less_i8_allocator_i8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6fac(__Cr_unique_ptr_cc60_ccc60::get(&raw const h)),
            );
            r = __Cr_unique_ptr_cc60_ccc60::release(&raw mut h);
            inserted = true;
        }
        pair_4865::new_1b6c(__tree_iterator_i8_f7c6::new(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const i32, __args2_3: *const i32) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_i32_ref_i32_ref((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_1a62_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_aeb8((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_8a04_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut __Cr_tuple_i32_ref_2c637,
    ) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_4a4a((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_1cb6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args2_4: *mut __Cr_tuple_i32_ref_42602,
    ) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_1548((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut i32, __args2_3: *mut i32) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_i32_ref_i32((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_const_i32_i32) -> pair_d6ca {
        let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b4ae::__construct_node_pair_const_i32_i32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const h),
                ),
            );
            r = unique_ptr_cba8::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const i32, __args2_3: *const i32) -> pair_d6ca {
        let mut parts = __tree_6390::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_26c9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_6390::__Cr___construct_node_i32_ref_i32_ref_i32_ref_i32_ref_2042_79e89(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let ___h = rt::guard(&raw mut h);
            __tree_6390::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_1328::get(&raw const h),
                ),
            );
            r = unique_ptr_1328::release(&raw mut h);
            inserted = true;
        }
        pair_d6ca::new_9d74(__tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(r), inserted)
    }
}

impl __tree_b927___emplace_unique_d65e_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_4589 {
        let mut parts = __tree_b927::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1a3b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b927::__construct_node_8974((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b927::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_d6e7(__Cr_unique_ptr_db01_cdb01::get(&raw const h)),
            );
            r = __Cr_unique_ptr_db01_cdb01::release(&raw mut h);
            inserted = true;
        }
        pair_4589::new_19d2(__tree_iterator_f4c3::new(r), inserted)
    }
}

impl __tree_b927___emplace_unique_0cba_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args2_4: *mut tuple,
    ) -> pair_4589 {
        let mut parts = __tree_b927::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1a3b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b927::__construct_node_4ee0((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b927::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_d6e7(__Cr_unique_ptr_db01_cdb01::get(&raw const h)),
            );
            r = __Cr_unique_ptr_db01_cdb01::release(&raw mut h);
            inserted = true;
        }
        pair_4589::new_19d2(__tree_iterator_f4c3::new(r), inserted)
    }
}

impl __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_20f33 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *const i32, __args2_3: *const u32) -> pair_00ad {
        let mut parts = __tree_d0de::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2568(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d0de::__Cr___construct_node_i32_ref_u32_ref_i32_ref_u32_ref_2042_941df(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let ___h = rt::guard(&raw mut h);
            __tree_d0de::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_e28d(unique_ptr_985a::get(&raw const h)),
            );
            r = unique_ptr_985a::release(&raw mut h);
            inserted = true;
        }
        pair_00ad::new_25e4(__tree_iterator_8063::new(r), inserted)
    }
}

impl __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1078_2b88b {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut i32, __args2_3: *mut u32) -> pair_00ad {
        let mut parts = __tree_d0de::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2568(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d0de::__Cr___construct_node_i32_ref_u32_ref_i32_ref_u32_ref_2042_b3869(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let ___h = rt::guard(&raw mut h);
            __tree_d0de::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_e28d(unique_ptr_985a::get(&raw const h)),
            );
            r = unique_ptr_985a::release(&raw mut h);
            inserted = true;
        }
        pair_00ad::new_25e4(__tree_iterator_8063::new(r), inserted)
    }
}

impl __tree_0a7e___emplace_unique_a656_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_e23f {
        let mut parts = __tree_0a7e::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8224(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0a7e::__construct_node_4f64((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_0a7e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_99a3(unique_ptr_cbc0::get(&raw const h)),
            );
            r = unique_ptr_cbc0::release(&raw mut h);
            inserted = true;
        }
        pair_e23f::new_2265(__tree_iterator_5447::new___tree_node_d46e_ptr(r), inserted)
    }
}

impl __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> pair_e23f {
        let mut parts = __tree_0a7e::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8224(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0a7e::__construct_node_pair_const_i32_MoveOnlyType_i32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_0a7e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_99a3(unique_ptr_cbc0::get(&raw const h)),
            );
            r = unique_ptr_cbc0::release(&raw mut h);
            inserted = true;
        }
        pair_e23f::new_2265(__tree_iterator_5447::new___tree_node_d46e_ptr(r), inserted)
    }
}

impl __tree_5374___emplace_unique_6ff2_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_562a {
        let mut parts = __tree_5374::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2363(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5374::__construct_node_22a7((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_5374::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_175c(unique_ptr_220b::get(&raw const h)),
            );
            r = unique_ptr_220b::release(&raw mut h);
            inserted = true;
        }
        pair_562a::new_c979(__tree_iterator_94fa::new(r), inserted)
    }
}

impl __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_i32_Constant) -> pair_d4c4 {
        let mut parts = __tree_ec7b::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_18a9(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_ec7b::__construct_node_pair_i32_Constant((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_ec7b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_5511(unique_ptr_da7d::get(&raw const h)),
            );
            r = unique_ptr_da7d::release(&raw mut h);
            inserted = true;
        }
        pair_d4c4::new_a0ff(__tree_iterator_e4d2::new(r), inserted)
    }
}

impl __tree_7d21___emplace_unique_5c52_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_d6c9 {
        let mut parts = __tree_7d21::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_bed0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_7d21::__construct_node_1787((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_7d21::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8b3f(unique_ptr_462c::get(&raw const h)),
            );
            r = unique_ptr_462c::release(&raw mut h);
            inserted = true;
        }
        pair_d6c9::new_357c(__tree_iterator_00d9::new___tree_node_54d3_ptr(r), inserted)
    }
}

impl __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_const_i32_Block_ptr) -> pair_d6c9 {
        let mut parts = __tree_7d21::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_bed0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_7d21::__construct_node_pair_const_i32_Block_ptr((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_7d21::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8b3f(unique_ptr_462c::get(&raw const h)),
            );
            r = unique_ptr_462c::release(&raw mut h);
            inserted = true;
        }
        pair_d6c9::new_357c(__tree_iterator_00d9::new___tree_node_54d3_ptr(r), inserted)
    }
}

impl __tree_adff___emplace_unique_pair_string_Value_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_string_Value) -> pair_4d57 {
        let mut parts = __tree_adff::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_48d2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_adff::__construct_node_pair_string_Value((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_adff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1e67(unique_ptr_a692::get(&raw const h)),
            );
            r = unique_ptr_a692::release(&raw mut h);
            inserted = true;
        }
        pair_4d57::new_7d22(__tree_iterator_5292::new(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_2381_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_fbf1 {
        let mut parts = __tree_dd3b::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0c50(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_dd3b::__construct_node_d9da((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1707(unique_ptr_039c::get(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair_fbf1::new_64f0(__tree_iterator_988f::new(r), inserted)
    }
}

impl __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_const_string_i32) -> pair_fbf1 {
        let mut parts = __tree_dd3b::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0c50(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_dd3b::__construct_node_pair_const_string_i32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_dd3b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1707(unique_ptr_039c::get(&raw const h)),
            );
            r = unique_ptr_039c::release(&raw mut h);
            inserted = true;
        }
        pair_fbf1::new_64f0(__tree_iterator_988f::new(r), inserted)
    }
}

impl __tree_a712___emplace_unique_0b93_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_6bc6 {
        let mut parts = __tree_a712::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_62c3(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_a712::__construct_node_4945((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_a712::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_ea9e(unique_ptr_a332::get(&raw const h)),
            );
            r = unique_ptr_a332::release(&raw mut h);
            inserted = true;
        }
        pair_6bc6::new_9500(__tree_iterator_5040::new(r), inserted)
    }
}

impl __tree_f332___emplace_unique_9422_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_c9ff {
        let mut parts = __tree_f332::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_4c2b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_f332::__construct_node_fec1((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_f332::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_7a71(unique_ptr_4190::get(&raw const h)),
            );
            r = unique_ptr_4190::release(&raw mut h);
            inserted = true;
        }
        pair_c9ff::new_86b1(__tree_iterator_a5d0::new(r), inserted)
    }
}

impl __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair_e928 {
        let mut parts = __tree_f6fe::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f65b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_f6fe::__construct_node_string_ref_ExportSnapshot((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_f6fe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c4e2(unique_ptr_3ef1::get(&raw const h)),
            );
            r = unique_ptr_3ef1::release(&raw mut h);
            inserted = true;
        }
        pair_e928::new_a65a(__tree_iterator_7924::new(r), inserted)
    }
}

impl __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut Global_Module,
    ) -> pair_693d {
        let mut parts = __tree_0e98::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_39e2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0e98::__construct_node_string_ref_Global_Module((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_0e98::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9060(unique_ptr_983b::get(&raw const h)),
            );
            r = unique_ptr_983b::release(&raw mut h);
            inserted = true;
        }
        pair_693d::new_5c13(__tree_iterator_9bf2::new(r), inserted)
    }
}

impl __tree_e42e___emplace_unique_7945_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_20da {
        let mut parts = __tree_e42e::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c427(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e42e::__construct_node_3cac((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_e42e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b438(unique_ptr_3fa0::get(&raw const h)),
            );
            r = unique_ptr_3fa0::release(&raw mut h);
            inserted = true;
        }
        pair_20da::new_a4ad(__tree_iterator_03f3::new___tree_node_977d_ptr(r), inserted)
    }
}

impl __tree_e42e___emplace_unique_b86e_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair_const_string_CapturedOperation,
    ) -> pair_20da {
        let mut parts = __tree_e42e::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c427(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e42e::__construct_node_6094((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_e42e::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b438(unique_ptr_3fa0::get(&raw const h)),
            );
            r = unique_ptr_3fa0::release(&raw mut h);
            inserted = true;
        }
        pair_20da::new_a4ad(__tree_iterator_03f3::new___tree_node_977d_ptr(r), inserted)
    }
}

impl __tree_5310___emplace_unique_e345_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_2a40 {
        let mut parts = __tree_5310::__Cr___find_equal_string_string_ref_1944_db4f1((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_7543(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5310::__construct_node_d303((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_5310::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_dd59f(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_2de3(unique_ptr_cd7f::__Cr_get_const_c7369(&raw const h)),
            );
            r = unique_ptr_cd7f::__Cr_release_0b3a4(&raw mut h);
            inserted = true;
        }
        pair_2a40::new_c161(__tree_iterator_1821::__Cr_new___tree_node_c7d7_ptr_a7e4e(r), inserted)
    }
}

impl __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair_string_CanonicalTypeIndex,
    ) -> pair_715f {
        let mut parts = __tree_2456::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8b71(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2456::__construct_node_pair_string_CanonicalTypeIndex((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_2456::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_dd1a(unique_ptr_5028::get(&raw const h)),
            );
            r = unique_ptr_5028::release(&raw mut h);
            inserted = true;
        }
        pair_715f::new_40d1(__tree_iterator_1ae8::new(r), inserted)
    }
}

impl __tree_dc5d___emplace_unique_fca6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_e6c8d,
        __args2_4: *mut tuple,
    ) -> pair_c924 {
        let mut parts = __tree_dc5d::__find_equal_u32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f5c5(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_dc5d::__construct_node_074b((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_dc5d::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a198(unique_ptr_7f6c::get(&raw const h)),
            );
            r = unique_ptr_7f6c::release(&raw mut h);
            inserted = true;
        }
        pair_c924::new_3d9b(__tree_iterator_e863::new(r), inserted)
    }
}

impl __tree_cd45___emplace_unique_7b15_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_usize_ref,
        __args2_4: *mut tuple,
    ) -> pair_39a9 {
        let mut parts = __tree_cd45::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3483(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_cd45::__construct_node_55b0((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_cd45::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c490(__Cr_unique_ptr_6153_26153::get(&raw const h)),
            );
            r = __Cr_unique_ptr_6153_26153::release(&raw mut h);
            inserted = true;
        }
        pair_39a9::new_f120(__tree_iterator_5d76::new(r), inserted)
    }
}

impl __tree_cd45___emplace_unique_09e0_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_usize_ref_70780,
        __args2_4: *mut tuple,
    ) -> pair_39a9 {
        let mut parts = __tree_cd45::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3483(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_cd45::__construct_node_cd20((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_cd45::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c490(__Cr_unique_ptr_6153_26153::get(&raw const h)),
            );
            r = __Cr_unique_ptr_6153_26153::release(&raw mut h);
            inserted = true;
        }
        pair_39a9::new_f120(__tree_iterator_5d76::new(r), inserted)
    }
}

impl __tree_36c3___emplace_unique_e714_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> pair_7709 {
        let mut parts = __tree_36c3::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_cd30(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_36c3::__construct_node_9622((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_36c3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6650(unique_ptr_cbb3::get(&raw const h)),
            );
            r = unique_ptr_cbb3::release(&raw mut h);
            inserted = true;
        }
        pair_7709::new_004e(__tree_iterator_ae44::new___tree_node_1750_ptr(r), inserted)
    }
}

impl __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut MoveOnlyType_usize,
    ) -> pair_7709 {
        let mut parts = __tree_36c3::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_cd30(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_36c3::__construct_node_usize_ref_MoveOnlyType_usize((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_36c3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6650(unique_ptr_cbb3::get(&raw const h)),
            );
            r = unique_ptr_cbb3::release(&raw mut h);
            inserted = true;
        }
        pair_7709::new_004e(__tree_iterator_ae44::new___tree_node_1750_ptr(r), inserted)
    }
}

impl __tree_461a___emplace_unique_49ca_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Isolate_UseCounterFeature,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_UseCounterFeature_ref,
        __args2_4: *mut tuple,
    ) -> pair_d47a {
        let mut parts = __tree_461a::__find_equal_UseCounterFeature((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1189(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_461a::__construct_node_c1d1((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_461a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8451(unique_ptr_7aab::get(&raw const h)),
            );
            r = unique_ptr_7aab::release(&raw mut h);
            inserted = true;
        }
        pair_d47a::new_5f51(__tree_iterator_dbbf::new(r), inserted)
    }
}

impl __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *mut MachineRepresentation,
        __args2_3: *const i32,
    ) -> pair_8b38 {
        let mut parts = __tree_5dee::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0674(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5dee::__construct_node_MachineRepresentation_i32_ref((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_5dee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_cde5(unique_ptr_d67b::get(&raw const h)),
            );
            r = unique_ptr_d67b::release(&raw mut h);
            inserted = true;
        }
        pair_8b38::new_d0cb(__tree_iterator_a877::new(r), inserted)
    }
}

impl __tree_c869___emplace_unique_c107_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_MachineRepresentation_ref,
        __args2_4: *mut tuple,
    ) -> pair_d25f {
        let mut parts = __tree_c869::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_5d6a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_c869::__construct_node_da1c((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_c869::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c03d(unique_ptr_6c22::get(&raw const h)),
            );
            r = unique_ptr_6c22::release(&raw mut h);
            inserted = true;
        }
        pair_d25f::new_1d3c(__tree_iterator_b035::new(r), inserted)
    }
}

impl __tree_c869___emplace_unique_4cf5_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *mut MachineRepresentation,
        __args2_3: *mut vector_AllocatedOperand,
    ) -> pair_d25f {
        let mut parts = __tree_c869::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_5d6a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_c869::__construct_node_b499((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_c869::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_c03d(unique_ptr_6c22::get(&raw const h)),
            );
            r = unique_ptr_6c22::release(&raw mut h);
            inserted = true;
        }
        pair_d25f::new_1d3c(__tree_iterator_b035::new(r), inserted)
    }
}

impl __tree_8ae9___emplace_unique_e76a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_MachineRepresentation_ref,
        __args2_4: *mut tuple,
    ) -> pair_9a0b {
        let mut parts = __tree_8ae9::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8cd1(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_8ae9::__construct_node_b112((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_8ae9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_07d2(unique_ptr_c849::get(&raw const h)),
            );
            r = unique_ptr_c849::release(&raw mut h);
            inserted = true;
        }
        pair_9a0b::new_d55e(__tree_iterator_35ef::new(r), inserted)
    }
}

impl __tree_8ae9___emplace_unique_61b6_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __args2: *mut MachineRepresentation,
        __args2_3: *mut vector_ConstantOperand,
    ) -> pair_9a0b {
        let mut parts = __tree_8ae9::__find_equal_MachineRepresentation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8cd1(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_8ae9::__construct_node_15d8((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_8ae9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_07d2(unique_ptr_c849::get(&raw const h)),
            );
            r = unique_ptr_c849::release(&raw mut h);
            inserted = true;
        }
        pair_9a0b::new_d55e(__tree_iterator_35ef::new(r), inserted)
    }
}

impl __tree_eda1___emplace_unique_963e_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const InstructionOperand, __args2: *mut pair_998d) -> pair_91cd {
        let mut parts = __tree_eda1::__find_equal_InstructionOperand((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c65e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_eda1::__construct_node_7013((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_eda1::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_5437(unique_ptr_16b0::get(&raw const h)),
            );
            r = unique_ptr_16b0::release(&raw mut h);
            inserted = true;
        }
        pair_91cd::new_6083(__tree_iterator_b2cb::new(r), inserted)
    }
}

impl __tree_2a69___emplace_unique_a716_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const InterpreterState_Key,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_Key_ref,
        __args2_4: *mut tuple,
    ) -> pair_1d2b {
        let mut parts = __tree_2a69::__find_equal_Key((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_e489(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2a69::__construct_node_752b((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_2a69::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_ce3b(unique_ptr_d00f::get(&raw const h)),
            );
            r = unique_ptr_d00f::release(&raw mut h);
            inserted = true;
        }
        pair_1d2b::new_e975(__tree_iterator_42c5::new(r), inserted)
    }
}

impl __tree_b22f___emplace_unique_3ea4_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const ShuffleKey,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_ShuffleKey_ref,
        __args2_4: *mut tuple,
    ) -> pair_adc8 {
        let mut parts = __tree_b22f::__find_equal_ShuffleKey((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3fb7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b22f::__construct_node_1d50((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b22f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3617(unique_ptr_0361::get(&raw const h)),
            );
            r = unique_ptr_0361::release(&raw mut h);
            inserted = true;
        }
        pair_adc8::new_eb39(__tree_iterator_33c5::new(r), inserted)
    }
}

impl __tree_string_0721___emplace_unique_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut string) -> pair_44d5 {
        let mut parts = __tree_string_0721::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3ff5(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_string_0721::__construct_node_string((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_string_0721::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6ef7(unique_ptr_23fa::__Cr_get_const_675af(&raw const h)),
            );
            r = unique_ptr_23fa::__Cr_release_21530(&raw mut h);
            inserted = true;
        }
        pair_44d5::new_f5fa(__tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_ef7f4(r), inserted)
    }
}

impl __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u8, __args2: *const u8) -> pair_d9e5 {
        let mut parts = __tree_u8_less_u8_allocator_u8::__find_equal_u8((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_e205(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_u8_less_u8_allocator_u8::__construct_node_u8_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_u8_less_u8_allocator_u8::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_95c9(unique_ptr_9a34::get(&raw const h)),
            );
            r = unique_ptr_9a34::release(&raw mut h);
            inserted = true;
        }
        pair_d9e5::new_19c1(__tree_iterator_u8_07f8::new(r), inserted)
    }
}

impl __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u32, __args2: *mut u32) -> pair_7414 {
        let mut parts = __tree_u32_less_u32_allocator_u32::__find_equal_u32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c94d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_u32_less_u32_allocator_u32::__construct_node_u32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_u32_less_u32_allocator_u32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_908c(unique_ptr_7285::get(&raw const h)),
            );
            r = unique_ptr_7285::release(&raw mut h);
            inserted = true;
        }
        pair_7414::new_c11f(__tree_iterator_u32_7c70::new(r), inserted)
    }
}

impl __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u64, __args2: *const u64) -> pair_1b60 {
        let mut parts = __tree_u64_less_u64_allocator_u64::__find_equal_u64((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ba79(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_u64_less_u64_allocator_u64::__construct_node_u64_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_u64_less_u64_allocator_u64::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8c2e(unique_ptr_ec4c::get(&raw const h)),
            );
            r = unique_ptr_ec4c::release(&raw mut h);
            inserted = true;
        }
        pair_1b60::new_aa2a(__tree_iterator_u64_778a::new(r), inserted)
    }
}

impl __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut usize) -> pair_9877 {
        let mut parts = __tree_usize_less_usize_allocator_usize::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c4a7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_usize_less_usize_allocator_usize::__construct_node_usize((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_usize_less_usize_allocator_usize::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9485(unique_ptr_242f::get(&raw const h)),
            );
            r = unique_ptr_242f::release(&raw mut h);
            inserted = true;
        }
        pair_9877::new_3309(__tree_iterator_usize_c8e3::new(r), inserted)
    }
}

impl __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut usize) -> pair_9877 {
        let mut parts = __tree_usize_less_usize_b382::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c4a7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_usize_less_usize_b382::__construct_node_usize((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_usize_less_usize_b382::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9485(unique_ptr_f048::get(&raw const h)),
            );
            r = unique_ptr_f048::release(&raw mut h);
            inserted = true;
        }
        pair_9877::new_3309(__tree_iterator_usize_c8e3::new(r), inserted)
    }
}

impl __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u16, __args2: *const u16) -> pair_64f5 {
        let mut parts = __tree_u16_less_u16_allocator_u16::__find_equal_u16((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f300(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_u16_less_u16_allocator_u16::__construct_node_u16_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_u16_less_u16_allocator_u16::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6a3d(__Cr_unique_ptr_03ba_603ba::get(&raw const h)),
            );
            r = __Cr_unique_ptr_03ba_603ba::release(&raw mut h);
            inserted = true;
        }
        pair_64f5::new_a0b5(__tree_iterator_u16_63a2::new(r), inserted)
    }
}

impl __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut NormalPage, __args2: *mut *mut NormalPage) -> pair_1af8 {
        let mut parts = __tree_NormalPage_ptr_d5d9::__find_equal_NormalPage_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_368a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_NormalPage_ptr_d5d9::__construct_node_NormalPage_ptr((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_NormalPage_ptr_d5d9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8288(unique_ptr_f771::get(&raw const h)),
            );
            r = unique_ptr_f771::release(&raw mut h);
            inserted = true;
        }
        pair_1af8::new_54df(__tree_iterator_NormalPage_ptr_4177::new(r), inserted)
    }
}

impl __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const Tagged_Smi, __args2: *mut Tagged_Smi) -> pair_120e {
        let mut parts = __tree_Tagged_Smi_480b::__find_equal_Tagged_Smi((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_319b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_Tagged_Smi_480b::__construct_node_Tagged_Smi((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_Tagged_Smi_480b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3145(unique_ptr_cde2::get(&raw const h)),
            );
            r = unique_ptr_cde2::release(&raw mut h);
            inserted = true;
        }
        pair_120e::new_de11(__tree_iterator_Tagged_Smi_4960::new(r), inserted)
    }
}

impl __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const InstructionOperand,
        __args2: *const InstructionOperand,
    ) -> pair_5285 {
        let mut parts = __tree_8dbe::__find_equal_InstructionOperand((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1f9d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_8dbe::__construct_node_InstructionOperand_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_8dbe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3ee7(unique_ptr_42a6::get(&raw const h)),
            );
            r = unique_ptr_42a6::release(&raw mut h);
            inserted = true;
        }
        pair_5285::new_47bb(__tree_iterator_9011::new(r), inserted)
    }
}

impl __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const OpIndex, __args2: *const OpIndex) -> pair_3a48 {
        let mut parts = __tree_OpIndex_6ba4::__find_equal_OpIndex((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_d668(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_OpIndex_6ba4::__construct_node_OpIndex_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_OpIndex_6ba4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_b963(unique_ptr_f80f::get(&raw const h)),
            );
            r = unique_ptr_f80f::release(&raw mut h);
            inserted = true;
        }
        pair_3a48::new_e52c(__tree_iterator_OpIndex_7dd7::new(r), inserted)
    }
}

impl __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut Node, __args2: *const *mut Node) -> pair_eff8 {
        let mut parts = __tree_Node_ptr_6ee6::__find_equal_Node_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a003(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_Node_ptr_6ee6::__construct_node_Node_ptr_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_Node_ptr_6ee6::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1b34(unique_ptr_eef6::get(&raw const h)),
            );
            r = unique_ptr_eef6::release(&raw mut h);
            inserted = true;
        }
        pair_eff8::new_4fc9(__tree_iterator_Node_ptr_4aab::new(r), inserted)
    }
}

impl __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut rt::c_void, __args2: *mut *mut rt::c_void) -> pair_c44d {
        let mut parts = __tree_void_ptr_60f7::__find_equal_void_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_35a2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_void_ptr_60f7::__construct_node_void_ptr((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_void_ptr_60f7::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_111f(unique_ptr_8cde::get(&raw const h)),
            );
            r = unique_ptr_8cde::release(&raw mut h);
            inserted = true;
        }
        pair_c44d::new_0036(__tree_iterator_void_ptr_6bf1::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e___emplace_unique_pair_const_i32_MoveOnlyType_i32_Lambda_1090 {
    pub this_: *mut __tree_0a7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e___emplace_unique_a656_Lambda_1090 {
    pub this_: *mut __tree_0a7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5310___emplace_unique_e345_Lambda_1090 {
    pub this_: *mut __tree_5310,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bb43___emplace_unique_MoveAssignable_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_bb43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4___emplace_unique_OpIndex_ref_Lambda_1090 {
    pub this_: *mut __tree_OpIndex_6ba4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Tagged_Smi_480b___emplace_unique_Tagged_Smi_Lambda_1090 {
    pub this_: *mut __tree_Tagged_Smi_480b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_461a___emplace_unique_49ca_Lambda_1090 {
    pub this_: *mut __tree_461a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6390___emplace_unique_i32_ref_i32_ref_Lambda_1090 {
    pub this_: *mut __tree_6390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_2381_Lambda_1090 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dd3b___emplace_unique_pair_const_string_i32_Lambda_1090 {
    pub this_: *mut __tree_dd3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_NormalPage_ptr_d5d9___emplace_unique_NormalPage_ptr_Lambda_1090 {
    pub this_: *mut __tree_NormalPage_ptr_d5d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee___emplace_unique_MachineRepresentation_i32_ref_Lambda_1090 {
    pub this_: *mut __tree_5dee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a712___emplace_unique_0b93_Lambda_1090 {
    pub this_: *mut __tree_a712,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2a69___emplace_unique_a716_Lambda_1090 {
    pub this_: *mut __tree_2a69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u64_less_u64_allocator_u64___emplace_unique_u64_ref_Lambda_1090 {
    pub this_: *mut __tree_u64_less_u64_allocator_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2456___emplace_unique_pair_string_CanonicalTypeIndex_Lambda_1090 {
    pub this_: *mut __tree_2456,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45___emplace_unique_7b15_Lambda_1090 {
    pub this_: *mut __tree_cd45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45___emplace_unique_09e0_Lambda_1090 {
    pub this_: *mut __tree_cd45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i16_less_i16_allocator_i16___emplace_unique_i16_ref_Lambda_1090 {
    pub this_: *mut __tree_i16_less_i16_allocator_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u8_less_u8_allocator_u8___emplace_unique_u8_ref_Lambda_1090 {
    pub this_: *mut __tree_u8_less_u8_allocator_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e98___emplace_unique_string_ref_Global_Module_Lambda_1090 {
    pub this_: *mut __tree_0e98,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869___emplace_unique_c107_Lambda_1090 {
    pub this_: *mut __tree_c869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869___emplace_unique_4cf5_Lambda_1090 {
    pub this_: *mut __tree_c869,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85___emplace_unique_RuneRange_Lambda_1090 {
    pub this_: *mut __tree_RuneRange_8d85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85___emplace_unique_RuneRange_ref_Lambda_1090 {
    pub this_: *mut __tree_RuneRange_8d85,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff___emplace_unique_pair_string_Value_Lambda_1090 {
    pub this_: *mut __tree_adff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i8_less_i8_allocator_i8___emplace_unique_i8_ref_Lambda_1090 {
    pub this_: *mut __tree_i8_less_i8_allocator_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3___emplace_unique_usize_ref_MoveOnlyType_usize_Lambda_1090 {
    pub this_: *mut __tree_36c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3___emplace_unique_e714_Lambda_1090 {
    pub this_: *mut __tree_36c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___emplace_unique_i32_Lambda_1090 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721___emplace_unique_string_Lambda_1090 {
    pub this_: *mut __tree_string_0721,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f___emplace_unique_3ea4_Lambda_1090 {
    pub this_: *mut __tree_b22f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8dbe___emplace_unique_InstructionOperand_ref_Lambda_1090 {
    pub this_: *mut __tree_8dbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_pair_const_i32_i32_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_8a04_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_i32_ref_i32_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_1a62_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_1cb6_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___emplace_unique_i32_ref_i32_ref_Lambda_1090 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Node_ptr_6ee6___emplace_unique_Node_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_Node_ptr_6ee6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i64_less_i64_allocator_i64___emplace_unique_i64_ref_Lambda_1090 {
    pub this_: *mut __tree_i64_less_i64_allocator_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_b11c___emplace_unique_i32_ref_Lambda_1090 {
    pub this_: *mut __tree_i32_less_i32_b11c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3cda___emplace_unique_NotAssignable_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_3cda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e354___emplace_unique_CopyAssignable_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_e354,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_BasePage_ptr_217d___emplace_unique_BasePage_ptr_ref_Lambda_1090 {
    pub this_: *mut __tree_BasePage_ptr_217d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f64_less_f64_allocator_f64___emplace_unique_f64_ref_Lambda_1090 {
    pub this_: *mut __tree_f64_less_f64_allocator_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u32_less_u32_allocator_u32___emplace_unique_u32_Lambda_1090 {
    pub this_: *mut __tree_u32_less_u32_allocator_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_allocator_usize___emplace_unique_usize_Lambda_1090 {
    pub this_: *mut __tree_usize_less_usize_allocator_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e___emplace_unique_7945_Lambda_1090 {
    pub this_: *mut __tree_e42e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e___emplace_unique_b86e_Lambda_1090 {
    pub this_: *mut __tree_e42e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_dc5d___emplace_unique_fca6_Lambda_1090 {
    pub this_: *mut __tree_dc5d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9___emplace_unique_e76a_Lambda_1090 {
    pub this_: *mut __tree_8ae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9___emplace_unique_61b6_Lambda_1090 {
    pub this_: *mut __tree_8ae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u16_less_u16_allocator_u16___emplace_unique_u16_ref_Lambda_1090 {
    pub this_: *mut __tree_u16_less_u16_allocator_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f332___emplace_unique_9422_Lambda_1090 {
    pub this_: *mut __tree_f332,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21___emplace_unique_5c52_Lambda_1090 {
    pub this_: *mut __tree_7d21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21___emplace_unique_pair_const_i32_Block_ptr_Lambda_1090 {
    pub this_: *mut __tree_7d21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_void_ptr_60f7___emplace_unique_void_ptr_Lambda_1090 {
    pub this_: *mut __tree_void_ptr_60f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_eda1___emplace_unique_963e_Lambda_1090 {
    pub this_: *mut __tree_eda1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_b382___emplace_unique_usize_Lambda_1090 {
    pub this_: *mut __tree_usize_less_usize_b382,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f6fe___emplace_unique_string_ref_ExportSnapshot_Lambda_1090 {
    pub this_: *mut __tree_f6fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5374___emplace_unique_6ff2_Lambda_1090 {
    pub this_: *mut __tree_5374,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927___emplace_unique_d65e_Lambda_1090 {
    pub this_: *mut __tree_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927___emplace_unique_0cba_Lambda_1090 {
    pub this_: *mut __tree_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ec7b___emplace_unique_pair_i32_Constant_Lambda_1090 {
    pub this_: *mut __tree_ec7b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize___emplace_unique_isize_ref_Lambda_1090 {
    pub this_: *mut __tree_isize_less_isize_allocator_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize___emplace_unique_isize_Lambda_1090 {
    pub this_: *mut __tree_isize_less_isize_allocator_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f32_less_f32_allocator_f32___emplace_unique_f32_ref_Lambda_1090 {
    pub this_: *mut __tree_f32_less_f32_allocator_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_98de3 {
    pub this_: *mut __tree_d0de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tree_d0de___emplace_unique_i32_ref_u32_ref_Lambda_1090_01113 {
    pub this_: *mut __tree_d0de,
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __emplace_hint_unique_i32(
        this: *mut Self,
        __p: __tree_const_iterator_i32_50d3,
        __args: *mut i32,
    ) -> pair_de53 {
        __Cr___try_key_extraction_i32_Lambda_Lambda_i32_Lambda_Lambda_i32_ref_106_13d29(
            __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109 { this_: this, __p },
            __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122 { this_: this, __p },
            __args,
        )
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn __emplace_hint_unique_pair_string_Value(
        this: *mut Self,
        __p: __tree_const_iterator_6732,
        __args: *mut pair_string_Value,
    ) -> pair_4d57 {
        __try_key_extraction_string_Lambda_2160(
            __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109 { this_: this, __p },
            __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122 { this_: this, __p },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109 {
    pub this_: *mut __tree_adff,
    pub __p: __tree_const_iterator_6732,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
    pub __p: __tree_const_iterator_i32_50d3,
}

impl __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1109 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut i32) -> pair_de53 {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_i32_less_i32_allocator_i32::__find_equal_i32___tree_const_iterator_i32_50d3(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f4e0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_i32_less_i32_allocator_i32::__construct_node_i32((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_34f4(unique_ptr_8cd4::get(&raw const h)),
            );
            r = unique_ptr_8cd4::release(&raw mut h);
            inserted = true;
        }
        pair_de53::new_987c(__tree_iterator_i32_4dcd::new(r), inserted)
    }
}

impl __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1109 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_string_Value) -> pair_4d57 {
        let mut dummy = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        let mut parts = __tree_adff::__find_equal_string___tree_const_iterator_6732(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_48d2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_adff::__construct_node_pair_string_Value((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_adff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1e67(unique_ptr_a692::get(&raw const h)),
            );
            r = unique_ptr_a692::release(&raw mut h);
            inserted = true;
        }
        pair_4d57::new_7d22(__tree_iterator_5292::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff___emplace_hint_unique_pair_string_Value_Lambda_1122 {
    pub this_: *mut __tree_adff,
    pub __p: __tree_const_iterator_6732,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___emplace_hint_unique_i32_Lambda_1122 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
    pub __p: __tree_const_iterator_i32_50d3,
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __insert_range_unique_const_i32_ptr_const_i32_ptr(
        this: *mut Self,
        mut __first: *const i32,
        __last: *const i32,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_34f4(unique_ptr_8cd4::release(
                    &mut rt::scoped(Self::__construct_node_i32_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_f4e0(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_34f4(Self::__root(this)),
        ));
        while __first != __last {
            __Cr___try_key_extraction_i32_Lambda_Lambda_i32_ref_Lambda_Lambda_i32_ref_106_72756(
                __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __insert_range_unique_fe8b(
        this: *mut Self,
        mut __first: *const pair_const_i32_i32,
        __last: *const pair_const_i32_i32,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::release(
                        &mut rt::scoped(Self::__construct_node_pair_const_i32_i32_ref(this, __first)).0,
                    ),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_26c9(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_i32_Lambda_1467(
                __tree_b4ae___insert_range_unique_fe8b_Lambda_1186 { this_: this, __max_node: &raw mut max_node },
                __tree_b4ae___insert_range_unique_fe8b_Lambda_1202 { this_: this, __max_node: &raw mut max_node },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn __insert_range_unique_3453(
        this: *mut Self,
        mut __first: *const pair_const_MachineRepresentation_i32,
        __last: *const pair_const_MachineRepresentation_i32,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_cde5(unique_ptr_d67b::release(
                    &mut rt::scoped(Self::__construct_node_bf13(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_0674(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_cde5(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_069b(
                __tree_5dee___insert_range_unique_3453_Lambda_1186 { this_: this, __max_node: &raw mut max_node },
                __tree_5dee___insert_range_unique_3453_Lambda_1202 { this_: this, __max_node: &raw mut max_node },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn __insert_range_unique_8460(
        this: *mut Self,
        mut __first: *const pair_const_ShuffleKey_6bb4,
        __last: *const pair_const_ShuffleKey_6bb4,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_3617(unique_ptr_0361::release(
                    &mut rt::scoped(Self::__construct_node_58be(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_3fb7(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_3617(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_ShuffleKey_b242(
                __tree_b22f___insert_range_unique_8460_Lambda_1186 { this_: this, __max_node: &raw mut max_node },
                __tree_b22f___insert_range_unique_8460_Lambda_1202 { this_: this, __max_node: &raw mut max_node },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __insert_range_unique_402a(
        this: *mut Self,
        mut __first: __tree_const_iterator_string_3d7e,
        __last: __tree_const_iterator_string_3d7e,
    ) {
        if op_eq___tree_const_iterator_string_3d7e_ref(__first, __last) {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_6ef7(unique_ptr_23fa::__Cr_release_21530(
                    &mut rt::scoped(Self::__construct_node_string_ref(
                        this,
                        __tree_const_iterator_string_3d7e::__Cr_op_deref_const_c6700(&raw const __first),
                    ))
                    .0,
                )),
            );
            __tree_const_iterator_string_3d7e::__Cr_op_inc_f5837(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast_3ff5(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_6ef7(Self::__root(this)),
        ));
        while op_ne___tree_const_iterator_string_3d7e_ref(__first, __last) {
            __try_key_extraction_string_Lambda_Lambda_string_ref(
                __tree_string_0721___insert_range_unique_402a_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_string_0721___insert_range_unique_402a_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_const_iterator_string_3d7e::__Cr_op_deref_const_c6700(&raw const __first),
            );
            __tree_const_iterator_string_3d7e::__Cr_op_inc_f5837(&raw mut __first);
        }
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __insert_range_unique_const_usize_ptr_const_usize_ptr(
        this: *mut Self,
        mut __first: *const usize,
        __last: *const usize,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_9485(unique_ptr_242f::release(
                    &mut rt::scoped(Self::__construct_node_usize_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_c4a7(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_9485(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_usize_Lambda_Lambda_usize_ref(__tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186 { this_: this, __max_node: &raw mut max_node }, __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202 { this_: this, __max_node: &raw mut max_node }, __first);
            __first = __first.add(1);
        }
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
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_f026(unique_ptr_dc55::release(
                    &mut rt::scoped(Self::__construct_node_AddressRegion_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_89db(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_f026(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_AddressRegion_7330(
                __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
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
        mut __first: __wrap_iter_const_PositionTableEntry_ptr,
        __last: __wrap_iter_const_PositionTableEntry_ptr,
    ) {
        if op_eq___wrap_iter_const_PositionTableEntry_ptr_ref(__first, __last) {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_1cf9(unique_ptr_f2a4::release(
                    &mut rt::scoped(Self::__construct_node_PositionTableEntry_ref(this, __first.op_deref())).0,
                )),
            );
            __wrap_iter_const_PositionTableEntry_ptr::op_inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast_3116(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_1cf9(Self::__root(this)),
        ));
        while !op_eq___wrap_iter_const_PositionTableEntry_ptr_ref(__first, __last) {
            __try_key_extraction_a97a(
                __tree_3934___insert_range_unique_04d2_Lambda_1186 { this_: this, __max_node: &raw mut max_node },
                __tree_3934___insert_range_unique_04d2_Lambda_1202 { this_: this, __max_node: &raw mut max_node },
                __first.op_deref(),
            );
            __wrap_iter_const_PositionTableEntry_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __insert_range_unique_070b(this: *mut Self, mut __first: *const OpIndex, __last: *const OpIndex) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_b963(unique_ptr_f80f::release(
                    &mut rt::scoped(Self::__construct_node_OpIndex_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_d668(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_b963(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_OpIndex_Lambda_dd39(
                __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl __tree_void_ptr_60f7 {
    #[inline]
    pub unsafe fn __insert_range_unique_3337(
        this: *mut Self,
        mut __first: *const *mut rt::c_void,
        __last: *const *mut rt::c_void,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_111f(unique_ptr_8cde::release(
                    &mut rt::scoped(Self::__construct_node_void_ptr_ref(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast_35a2(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_111f(Self::__root(this)),
        ));
        while __first != __last {
            __try_key_extraction_void_ptr_Lambda_f8e2(
                __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first,
            );
            __first = __first.add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186 {
    pub this_: *mut __tree_OpIndex_6ba4,
    pub __max_node: *mut *mut __tree_node_OpIndex_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee___insert_range_unique_3453_Lambda_1186 {
    pub this_: *mut __tree_5dee,
    pub __max_node: *mut *mut __tree_node_1bd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3934___insert_range_unique_04d2_Lambda_1186 {
    pub this_: *mut __tree_3934,
    pub __max_node: *mut *mut __tree_node_PositionTableEntry_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
    pub __max_node: *mut *mut __tree_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721___insert_range_unique_402a_Lambda_1186 {
    pub this_: *mut __tree_string_0721,
    pub __max_node: *mut *mut __tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f___insert_range_unique_8460_Lambda_1186 {
    pub this_: *mut __tree_b22f,
    pub __max_node: *mut *mut __tree_node_3c58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___insert_range_unique_fe8b_Lambda_1186 {
    pub this_: *mut __tree_b4ae,
    pub __max_node: *mut *mut __tree_node___value_type_i32_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186 {
    pub this_: *mut __tree_usize_less_usize_allocator_usize,
    pub __max_node: *mut *mut __tree_node_usize_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186 {
    pub this_: *mut __tree_void_ptr_60f7,
    pub __max_node: *mut *mut __tree_node_void_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186 {
    pub this_: *mut __tree_AddressRegion_e6d1,
    pub __max_node: *mut *mut __tree_node_AddressRegion_void_ptr,
}

impl __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __val: *const i32) {
        if (*__tree_i32_less_i32_allocator_i32::value_comp((*this).this_))
            .__Cr_call_i32_ref_i32_ref_const_d4e36(*__tree_node_i32_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_i32_less_i32_allocator_i32::__construct_node_i32_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_i32_less_i32_allocator_i32::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_93c2(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_34f4(unique_ptr_8cd4::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_8cd4::release(&raw mut nd);
        } else {
            let mut parts = __tree_i32_less_i32_allocator_i32::__find_equal_i32((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_i32_less_i32_allocator_i32::__construct_node_i32_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_i32_less_i32_allocator_i32::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_34f4(unique_ptr_8cd4::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_b4ae___insert_range_unique_fe8b_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __val: *const pair_const_i32_i32) {
        if (*__tree_b4ae::value_comp((*this).this_))
            .call(*__tree_node___value_type_i32_i32_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_b4ae::__construct_node_pair_const_i32_i32_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_b4ae::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_f246(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    unique_ptr_cba8::get(&raw const nd),
                ),
            );
            *(*this).__max_node = unique_ptr_cba8::release(&raw mut nd);
        } else {
            let mut parts = __tree_b4ae::__find_equal_i32((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_b4ae::__construct_node_pair_const_i32_i32_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_b4ae::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                        unique_ptr_cba8::release(&raw mut nd_2),
                    ),
                );
            }
        }
    }
}

impl __tree_5dee___insert_range_unique_3453_Lambda_1186 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const MachineRepresentation,
        __val: *const pair_const_MachineRepresentation_i32,
    ) {
        if (*__tree_5dee::value_comp((*this).this_)).call(*__tree_node_1bd3::__get_value(*(*this).__max_node), *__key) {
            let mut nd = __tree_5dee::__construct_node_bf13((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_5dee::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_592d(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_cde5(unique_ptr_d67b::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_d67b::release(&raw mut nd);
        } else {
            let mut parts = __tree_5dee::__find_equal_MachineRepresentation((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_5dee::__construct_node_bf13((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_5dee::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_cde5(unique_ptr_d67b::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_b22f___insert_range_unique_8460_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const ShuffleKey, __val: *const pair_const_ShuffleKey_6bb4) {
        if (*__tree_b22f::value_comp((*this).this_)).call(__tree_node_3c58::__get_value(*(*this).__max_node), *__key) {
            let mut nd = __tree_b22f::__construct_node_58be((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_b22f::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_f7fc(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_3617(unique_ptr_0361::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_0361::release(&raw mut nd);
        } else {
            let mut parts = __tree_b22f::__find_equal_ShuffleKey((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_b22f::__construct_node_58be((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_b22f::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_3617(unique_ptr_0361::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_string_0721___insert_range_unique_402a_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __val: *const string) {
        if (*__tree_string_0721::value_comp((*this).this_))
            .call(__tree_node_string_void_ptr::__Cr___get_value_b1d25(*(*this).__max_node), __key)
        {
            let mut nd = __tree_string_0721::__construct_node_string_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_string_0721::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_7c49(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_6ef7(unique_ptr_23fa::__Cr_get_const_675af(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_23fa::__Cr_release_21530(&raw mut nd);
        } else {
            let mut parts = __tree_string_0721::__find_equal_string((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_string_0721::__construct_node_string_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_string_0721::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_6ef7(unique_ptr_23fa::__Cr_release_21530(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __val: *const usize) {
        if (*__tree_usize_less_usize_allocator_usize::value_comp((*this).this_))
            .call(*__tree_node_usize_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_usize_less_usize_allocator_usize::__construct_node_usize_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_usize_less_usize_allocator_usize::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_2d61(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_9485(unique_ptr_242f::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_242f::release(&raw mut nd);
        } else {
            let mut parts = __tree_usize_less_usize_allocator_usize::__find_equal_usize((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 =
                    __tree_usize_less_usize_allocator_usize::__construct_node_usize_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_usize_less_usize_allocator_usize::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_9485(unique_ptr_242f::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const AddressRegion, __val: *const AddressRegion) {
        if (*__tree_AddressRegion_e6d1::value_comp((*this).this_))
            .call(*__tree_node_AddressRegion_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_AddressRegion_e6d1::__construct_node_AddressRegion_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_AddressRegion_e6d1::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_597a(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_f026(unique_ptr_dc55::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_dc55::release(&raw mut nd);
        } else {
            let mut parts = __tree_AddressRegion_e6d1::__find_equal_AddressRegion((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_AddressRegion_e6d1::__construct_node_AddressRegion_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_AddressRegion_e6d1::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_f026(unique_ptr_dc55::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_3934___insert_range_unique_04d2_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const PositionTableEntry, __val: *const PositionTableEntry) {
        if (*__tree_3934::value_comp((*this).this_))
            .call(*__tree_node_PositionTableEntry_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_3934::__construct_node_PositionTableEntry_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_3934::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_a177(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_1cf9(unique_ptr_f2a4::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_f2a4::release(&raw mut nd);
        } else {
            let mut parts = __tree_3934::__find_equal_PositionTableEntry((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_3934::__construct_node_PositionTableEntry_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_3934::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_1cf9(unique_ptr_f2a4::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const OpIndex, __val: *const OpIndex) {
        if (*__tree_OpIndex_6ba4::value_comp((*this).this_))
            .call(*__tree_node_OpIndex_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_OpIndex_6ba4::__construct_node_OpIndex_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_OpIndex_6ba4::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_4428(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_b963(unique_ptr_f80f::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_f80f::release(&raw mut nd);
        } else {
            let mut parts = __tree_OpIndex_6ba4::__find_equal_OpIndex((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_OpIndex_6ba4::__construct_node_OpIndex_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_OpIndex_6ba4::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_b963(unique_ptr_f80f::release(&raw mut nd_2)),
                );
            }
        }
    }
}

impl __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut rt::c_void, __val: *const *mut rt::c_void) {
        if (*__tree_void_ptr_60f7::value_comp((*this).this_))
            .call(*__tree_node_void_ptr_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_void_ptr_60f7::__construct_node_void_ptr_ref((*this).this_, __val);
            let ___nd = rt::guard(&raw mut nd);
            __tree_void_ptr_60f7::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_69e8(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right_,
                __static_fancy_pointer_cast_111f(unique_ptr_8cde::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_8cde::release(&raw mut nd);
        } else {
            let mut parts = __tree_void_ptr_60f7::__find_equal_void_ptr((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_void_ptr_60f7::__construct_node_void_ptr_ref((*this).this_, __val);
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_void_ptr_60f7::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_111f(unique_ptr_8cde::release(&raw mut nd_2)),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4___insert_range_unique_070b_Lambda_1202 {
    pub this_: *mut __tree_OpIndex_6ba4,
    pub __max_node: *mut *mut __tree_node_OpIndex_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee___insert_range_unique_3453_Lambda_1202 {
    pub this_: *mut __tree_5dee,
    pub __max_node: *mut *mut __tree_node_1bd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3934___insert_range_unique_04d2_Lambda_1202 {
    pub this_: *mut __tree_3934,
    pub __max_node: *mut *mut __tree_node_PositionTableEntry_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___insert_range_unique_const_i32_ptr_const_i32_ptr_Lambda_1202 {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
    pub __max_node: *mut *mut __tree_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721___insert_range_unique_402a_Lambda_1202 {
    pub this_: *mut __tree_string_0721,
    pub __max_node: *mut *mut __tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f___insert_range_unique_8460_Lambda_1202 {
    pub this_: *mut __tree_b22f,
    pub __max_node: *mut *mut __tree_node_3c58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___insert_range_unique_fe8b_Lambda_1202 {
    pub this_: *mut __tree_b4ae,
    pub __max_node: *mut *mut __tree_node___value_type_i32_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_allocator_usize___insert_range_unique_const_usize_ptr_const_usize_ptr_Lambda_1202 {
    pub this_: *mut __tree_usize_less_usize_allocator_usize,
    pub __max_node: *mut *mut __tree_node_usize_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_void_ptr_60f7___insert_range_unique_3337_Lambda_1202 {
    pub this_: *mut __tree_void_ptr_60f7,
    pub __max_node: *mut *mut __tree_node_void_ptr_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_AddressRegion_e6d1___insert_range_unique_adf4_Lambda_1202 {
    pub this_: *mut __tree_AddressRegion_e6d1,
    pub __max_node: *mut *mut __tree_node_AddressRegion_void_ptr,
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn find_const_CopyAssignable_ptr(
        this: *mut Self,
        __key: *const *const CopyAssignable,
    ) -> __tree_iterator_c95c {
        let mut parts = Self::__find_equal_const_CopyAssignable_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_c95c::new(__static_fancy_pointer_cast_b5ab(*match_))
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn find_const_MoveAssignable_ptr(
        this: *mut Self,
        __key: *const *const MoveAssignable,
    ) -> __tree_iterator_669c {
        let mut parts = Self::__find_equal_const_MoveAssignable_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_669c::new(__static_fancy_pointer_cast_8e5e(*match_))
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn find_const_NotAssignable_ptr(
        this: *mut Self,
        __key: *const *const NotAssignable,
    ) -> __tree_iterator_fc4b {
        let mut parts = Self::__find_equal_const_NotAssignable_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_fc4b::new(__static_fancy_pointer_cast_88f8(*match_))
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn find_isize(this: *mut Self, __key: *const isize) -> __tree_iterator_isize_eb40 {
        let mut parts = Self::__find_equal_isize(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_isize_eb40::new(__static_fancy_pointer_cast_9403(*match_))
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn find_RuneRange(this: *mut Self, __key: *const RuneRange) -> __tree_iterator_RuneRange_33a8 {
        let mut parts = Self::__find_equal_RuneRange(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_RuneRange_33a8::new(__static_fancy_pointer_cast_1cdb(*match_))
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_730f {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(__static_fancy_pointer_cast_26c9(
            *match_,
        ))
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_8063 {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_8063::new(__static_fancy_pointer_cast_2568(*match_))
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_94fa {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_94fa::new(__static_fancy_pointer_cast_2363(*match_))
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_00d9 {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_00d9::new___tree_node_54d3_ptr(__static_fancy_pointer_cast_bed0(*match_))
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn find_const_i8_ptr(this: *mut Self, __key: *const *const i8) -> __tree_iterator_5040 {
        let mut parts = Self::__find_equal_const_i8_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_5040::new(__static_fancy_pointer_cast_62c3(*match_))
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_7924 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_7924::new(__static_fancy_pointer_cast_f65b(*match_))
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn find_i8_array(this: *mut Self, __key: *const [i8; 9]) -> __tree_iterator_9bf2 {
        let mut parts = Self::__find_equal_i8_array(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_9bf2::new(__static_fancy_pointer_cast_39e2(*match_))
    }

    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_9bf2 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_9bf2::new(__static_fancy_pointer_cast_39e2(*match_))
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn find_usize(this: *mut Self, __key: *const usize) -> __tree_iterator_ae44 {
        let mut parts = Self::__find_equal_usize(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_ae44::new___tree_node_1750_ptr(__static_fancy_pointer_cast_cd30(*match_))
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn find_MachineRepresentation(
        this: *mut Self,
        __key: *const MachineRepresentation,
    ) -> __tree_iterator_a877 {
        let mut parts = Self::__find_equal_MachineRepresentation(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a877::new(__static_fancy_pointer_cast_0674(*match_))
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn find_MachineRepresentation(
        this: *mut Self,
        __key: *const MachineRepresentation,
    ) -> __tree_iterator_b035 {
        let mut parts = Self::__find_equal_MachineRepresentation(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_b035::new(__static_fancy_pointer_cast_5d6a(*match_))
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn find_MachineRepresentation(
        this: *mut Self,
        __key: *const MachineRepresentation,
    ) -> __tree_iterator_35ef {
        let mut parts = Self::__find_equal_MachineRepresentation(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_35ef::new(__static_fancy_pointer_cast_8cd1(*match_))
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn find_InstructionOperand(this: *mut Self, __key: *const InstructionOperand) -> __tree_iterator_b2cb {
        let mut parts = Self::__find_equal_InstructionOperand(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_b2cb::new(__static_fancy_pointer_cast_c65e(*match_))
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn find_Key(this: *mut Self, __key: *const InterpreterState_Key) -> __tree_iterator_42c5 {
        let mut parts = Self::__find_equal_Key(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_42c5::new(__static_fancy_pointer_cast_e489(*match_))
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn find_ShuffleKey(this: *mut Self, __key: *const ShuffleKey) -> __tree_iterator_33c5 {
        let mut parts = Self::__find_equal_ShuffleKey(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_33c5::new(__static_fancy_pointer_cast_3fb7(*match_))
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn find_PositionTableEntry(this: *mut Self, __key: *const PositionTableEntry) -> __tree_iterator_8062 {
        let mut parts = Self::__find_equal_PositionTableEntry(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_8062::new(__static_fancy_pointer_cast_3116(*match_))
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn find_InstructionOperand(this: *mut Self, __key: *const InstructionOperand) -> __tree_iterator_9011 {
        let mut parts = Self::__find_equal_InstructionOperand(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_9011::new(__static_fancy_pointer_cast_1f9d(*match_))
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn find_i32_const(this: *const Self, __key: *const i32) -> __tree_const_iterator_i32_50d3 {
        let mut parts = Self::__find_equal_i32_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_i32_50d3::new___tree_node_i32_void_ptr_ptr(__static_fancy_pointer_cast_f4e0(*match_))
    }
}

impl __tree_b5e7 {
    #[inline]
    pub unsafe fn find_const_AstRawString_ptr_const(
        this: *const Self,
        __key: *const *const AstRawString,
    ) -> __tree_const_iterator_ff28 {
        let mut parts = Self::__find_equal_const_AstRawString_ptr_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_ff28::new___tree_node_a337_ptr(__static_fancy_pointer_cast_7c04(*match_))
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn find_i32_const(this: *const Self, __key: *const i32) -> __tree_const_iterator_5da7 {
        let mut parts = Self::__find_equal_i32_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_5da7::new___tree_node___value_type_i32_i32_void_ptr_ptr(__static_fancy_pointer_cast_26c9(
            *match_,
        ))
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn find_i32_const(this: *const Self, __key: *const i32) -> __tree_const_iterator_c4c2 {
        let mut parts = Self::__find_equal_i32_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_c4c2::new___tree_node___value_type_i32_u32_void_ptr_ptr(__static_fancy_pointer_cast_2568(
            *match_,
        ))
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn find_i32(this: *const Self, __key: *const i32) -> __tree_const_iterator_8b6e {
        let mut parts = Self::__find_equal_i32_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_8b6e::new___tree_node_caf4_ptr(__static_fancy_pointer_cast_18a9(*match_))
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_d3b5 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_d3b5::new___tree_node_977d_ptr(__static_fancy_pointer_cast_c427(*match_))
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn find_u32(this: *const Self, __key: *const u32) -> __tree_const_iterator_9e97 {
        let mut parts = Self::__find_equal_u32_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_9e97::new(__static_fancy_pointer_cast_719b(*match_))
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn find_Key_const(this: *const Self, __key: *const InterpreterState_Key) -> __tree_const_iterator_17de {
        let mut parts = Self::__find_equal_Key_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_17de::new___tree_node___value_type_Key_Key_void_ptr_ptr(__static_fancy_pointer_cast_e489(
            *match_,
        ))
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn find_OpIndex(this: *const Self, __key: *const OpIndex) -> __tree_const_iterator_OpIndex_202a {
        let mut parts = Self::__find_equal_OpIndex_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_OpIndex_202a::new___tree_node_OpIndex_void_ptr_ptr(__static_fancy_pointer_cast_d668(
            *match_,
        ))
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __find_equal_i32_const(this: *const Self, __v: *const i32) -> pair_552f {
        Self::__find_equal_i32(this as *mut Self, __v)
    }
}

impl __tree_a9f2 {
    #[inline]
    pub unsafe fn __find_equal_const_AstRawString_ptr_const(
        this: *const Self,
        __v: *const *const AstRawString,
    ) -> pair_552f {
        Self::__find_equal_const_AstRawString_ptr(this as *mut Self, __v)
    }
}

impl __tree_6a1b {
    #[inline]
    pub unsafe fn __find_equal_const_AstRawString_ptr_const(
        this: *const Self,
        __v: *const *const AstRawString,
    ) -> pair_552f {
        Self::__find_equal_const_AstRawString_ptr(this as *mut Self, __v)
    }
}

impl __tree_b5e7 {
    #[inline]
    pub unsafe fn __find_equal_const_AstRawString_ptr_const(
        this: *const Self,
        __v: *const *const AstRawString,
    ) -> pair_552f {
        Self::__find_equal_const_AstRawString_ptr(this as *mut Self, __v)
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __find_equal_i32_const(this: *const Self, __v: *const i32) -> pair_552f {
        Self::__find_equal_i32(this as *mut Self, __v)
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn __find_equal_i32_const(this: *const Self, __v: *const i32) -> pair_552f {
        Self::__find_equal_i32(this as *mut Self, __v)
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_5310 {
    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_3b93b(
        this: *const Self,
        __v: *const [i8; 19],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_ad1ae(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_ce65c(
        this: *const Self,
        __v: *const [i8; 23],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_7c53c(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_820f8(
        this: *const Self,
        __v: *const [i8; 3],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_fc6d5(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_7ba50(
        this: *const Self,
        __v: *const [i8; 4],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_f085f(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_36985(
        this: *const Self,
        __v: *const [i8; 5],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_1cb37(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_fca67(
        this: *const Self,
        __v: *const [i8; 6],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_5428a(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_e9e3b(
        this: *const Self,
        __v: *const [i8; 7],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_15849(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_a52a7(
        this: *const Self,
        __v: *const [i8; 8],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_ef6f9(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_const_1437_d3323(
        this: *const Self,
        __v: *const [i8; 9],
    ) -> pair_552f {
        Self::__Cr___find_equal_i8_array_i8_array_ref_1944_80185(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __Cr___find_equal_string_string_ref_const_1437_58c66(
        this: *const Self,
        __v: *const string,
    ) -> pair_552f {
        Self::__Cr___find_equal_string_string_ref_1944_db4f1(this as *mut Self, __v)
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __find_equal_u32_const(this: *const Self, __v: *const u32) -> pair_552f {
        Self::__find_equal_u32(this as *mut Self, __v)
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __find_equal_Key_const(this: *const Self, __v: *const InterpreterState_Key) -> pair_552f {
        Self::__find_equal_Key(this as *mut Self, __v)
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __find_equal_OpIndex_const(this: *const Self, __v: *const OpIndex) -> pair_552f {
        Self::__find_equal_OpIndex(this as *mut Self, __v)
    }
}

impl __tree_e354 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_e37d) {
        __tree_e354___tree_deleter::call(&mut __tree_e354___tree_deleter::new(this as *mut allocator_7a9c), __nd);
    }
}

impl __tree_bb43 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_2327) {
        __tree_bb43___tree_deleter::call(&mut __tree_bb43___tree_deleter::new(this as *mut allocator_154b), __nd);
    }
}

impl __tree_3cda {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_const_NotAssignable_ptr_void_ptr) {
        __tree_3cda___tree_deleter::call(&mut __tree_3cda___tree_deleter::new(this as *mut allocator_0d14), __nd);
    }
}

impl __tree_BasePage_ptr_217d {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_BasePage_ptr_void_ptr) {
        __tree_BasePage_ptr_217d___tree_deleter::call(
            &mut __tree_BasePage_ptr_217d___tree_deleter::new(this as *mut allocator_1c61),
            __nd,
        );
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_f64_void_ptr) {
        __tree_f64_less_f64_allocator_f64___tree_deleter::call(
            &mut __tree_f64_less_f64_allocator_f64___tree_deleter::new(this as *mut allocator___tree_node_f64_void_ptr),
            __nd,
        );
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_f32_void_ptr) {
        __tree_f32_less_f32_allocator_f32___tree_deleter::call(
            &mut __tree_f32_less_f32_allocator_f32___tree_deleter::new(this as *mut allocator___tree_node_f32_void_ptr),
            __nd,
        );
    }
}

impl __tree_i32_less_i32_b11c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_i32_void_ptr) {
        __tree_i32_less_i32_b11c___tree_deleter::call(
            &mut __tree_i32_less_i32_b11c___tree_deleter::new(&raw mut (*this).__node_alloc_),
            __nd,
        );
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_i32_void_ptr) {
        __tree_i32_less_i32_ZoneIntAllocator___tree_deleter::call(
            &mut __tree_i32_less_i32_ZoneIntAllocator___tree_deleter::new(&raw mut (*this).__node_alloc_),
            __nd,
        );
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_i64_void_ptr) {
        __tree_i64_less_i64_allocator_i64___tree_deleter::call(
            &mut __tree_i64_less_i64_allocator_i64___tree_deleter::new(this as *mut allocator___tree_node_i64_void_ptr),
            __nd,
        );
    }
}

impl __tree_isize_less_isize_allocator_isize {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_isize_void_ptr) {
        __tree_isize_less_isize_allocator_isize___tree_deleter::call(
            &mut __tree_isize_less_isize_allocator_isize___tree_deleter::new(
                this as *mut allocator___tree_node_isize_void_ptr,
            ),
            __nd,
        );
    }
}

impl __tree_RuneRange_8d85 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_RuneRange_void_ptr) {
        __tree_RuneRange_8d85___tree_deleter::call(
            &mut __tree_RuneRange_8d85___tree_deleter::new(this as *mut allocator___tree_node_RuneRange_void_ptr),
            __nd,
        );
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_i16_void_ptr) {
        __tree_i16_less_i16_allocator_i16___tree_deleter::call(
            &mut __tree_i16_less_i16_allocator_i16___tree_deleter::new(this as *mut allocator___tree_node_i16_void_ptr),
            __nd,
        );
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_i8_void_ptr) {
        __tree_i8_less_i8_allocator_i8___tree_deleter::call(
            &mut __tree_i8_less_i8_allocator_i8___tree_deleter::new(this as *mut allocator___tree_node_i8_void_ptr),
            __nd,
        );
    }
}

impl __tree_c771 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_fee5) {
        __tree_c771___tree_deleter::call(&mut __tree_c771___tree_deleter::new(this as *mut allocator_a093), __nd);
    }
}

impl __tree_b927 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_i32_string_void_ptr) {
        __tree_b927___tree_deleter::call(&mut __tree_b927___tree_deleter::new(this as *mut allocator_d23a), __nd);
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_i32_u32_void_ptr) {
        __tree_d0de___tree_deleter::call(&mut __tree_d0de___tree_deleter::new(&raw mut (*this).__node_alloc_), __nd);
    }
}

impl __tree_0a7e {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_d46e) {
        __tree_0a7e___tree_deleter::call(&mut __tree_0a7e___tree_deleter::new(this as *mut allocator_e7c9), __nd);
    }
}

impl __tree_5374 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_24d6) {
        __tree_5374___tree_deleter::call(&mut __tree_5374___tree_deleter::new(this as *mut allocator_8295), __nd);
    }
}

impl __tree_ec7b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_caf4) {
        __tree_ec7b___tree_deleter::call(&mut __tree_ec7b___tree_deleter::new(this as *mut allocator_c204), __nd);
    }
}

impl __tree_7d21 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_54d3) {
        __tree_7d21___tree_deleter::call(&mut __tree_7d21___tree_deleter::new(this as *mut allocator_0e9e), __nd);
    }
}

impl __tree_adff {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_40e4) {
        __tree_adff___tree_deleter::call(&mut __tree_adff___tree_deleter::new(this as *mut allocator_856a), __nd);
    }
}

impl __tree_a712 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_f348) {
        __tree_a712___tree_deleter::call(&mut __tree_a712___tree_deleter::new(this as *mut allocator_c820), __nd);
    }
}

impl __tree_f332 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_e372) {
        __tree_f332___tree_deleter::call(&mut __tree_f332___tree_deleter::new(this as *mut allocator_176d), __nd);
    }
}

impl __tree_f6fe {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_7ddf) {
        __tree_f6fe___tree_deleter::call(&mut __tree_f6fe___tree_deleter::new(this as *mut allocator_3e41), __nd);
    }
}

impl __tree_0e98 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_8d84) {
        __tree_0e98___tree_deleter::call(&mut __tree_0e98___tree_deleter::new(this as *mut allocator_5891), __nd);
    }
}

impl __tree_e42e {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_977d) {
        __tree_e42e___tree_deleter::call(&mut __tree_e42e___tree_deleter::new(this as *mut allocator_f882), __nd);
    }
}

impl __tree_2456 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_ce73) {
        __tree_2456___tree_deleter::call(&mut __tree_2456___tree_deleter::new(this as *mut allocator_36cd), __nd);
    }
}

impl __tree_cd45 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_usize_bool_void_ptr) {
        __tree_cd45___tree_deleter::call(&mut __tree_cd45___tree_deleter::new(this as *mut allocator_8435), __nd);
    }
}

impl __tree_36c3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_1750) {
        __tree_36c3___tree_deleter::call(&mut __tree_36c3___tree_deleter::new(this as *mut allocator_94d0), __nd);
    }
}

impl __tree_ea3b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_b088) {
        __tree_ea3b___tree_deleter::call(&mut __tree_ea3b___tree_deleter::new(this as *mut allocator_88eb), __nd);
    }
}

impl __tree_461a {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_dc66) {
        __tree_461a___tree_deleter::call(&mut __tree_461a___tree_deleter::new(this as *mut allocator_2c6d), __nd);
    }
}

impl __tree_5dee {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_1bd3) {
        __tree_5dee___tree_deleter::call(&mut __tree_5dee___tree_deleter::new(this as *mut allocator_ef4a), __nd);
    }
}

impl __tree_c869 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_0594) {
        __tree_c869___tree_deleter::call(&mut __tree_c869___tree_deleter::new(this as *mut allocator_87bb), __nd);
    }
}

impl __tree_8ae9 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_5996) {
        __tree_8ae9___tree_deleter::call(&mut __tree_8ae9___tree_deleter::new(this as *mut allocator_6e99), __nd);
    }
}

impl __tree_eda1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_4573) {
        __tree_eda1___tree_deleter::call(&mut __tree_eda1___tree_deleter::new(this as *mut allocator_910e), __nd);
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_Key_Key_void_ptr) {
        __tree_2a69___tree_deleter::call(&mut __tree_2a69___tree_deleter::new(this as *mut allocator_0e19), __nd);
    }
}

impl __tree_b22f {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_3c58) {
        __tree_b22f___tree_deleter::call(&mut __tree_b22f___tree_deleter::new(this as *mut allocator_e324), __nd);
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_string_void_ptr) {
        __tree_string_0721___tree_deleter::call(
            &mut __tree_string_0721___tree_deleter::new(this as *mut allocator___tree_node_string_void_ptr),
            __nd,
        );
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_u8_void_ptr) {
        __tree_u8_less_u8_allocator_u8___tree_deleter::call(
            &mut __tree_u8_less_u8_allocator_u8___tree_deleter::new(this as *mut allocator___tree_node_u8_void_ptr),
            __nd,
        );
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_u64_void_ptr) {
        __tree_u64_less_u64_allocator_u64___tree_deleter::call(
            &mut __tree_u64_less_u64_allocator_u64___tree_deleter::new(this as *mut allocator___tree_node_u64_void_ptr),
            __nd,
        );
    }
}

impl __tree_usize_less_usize_b382 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_usize_void_ptr) {
        __tree_usize_less_usize_b382___tree_deleter::call(
            &mut __tree_usize_less_usize_b382___tree_deleter::new(
                this as *mut StrongRootAllocator___tree_node_usize_void_ptr,
            ),
            __nd,
        );
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_u16_void_ptr) {
        __tree_u16_less_u16_allocator_u16___tree_deleter::call(
            &mut __tree_u16_less_u16_allocator_u16___tree_deleter::new(this as *mut allocator___tree_node_u16_void_ptr),
            __nd,
        );
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_NormalPage_ptr_void_ptr) {
        __tree_NormalPage_ptr_d5d9___tree_deleter::call(
            &mut __tree_NormalPage_ptr_d5d9___tree_deleter::new(this as *mut allocator_b59d),
            __nd,
        );
    }
}

impl __tree_3934 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_PositionTableEntry_void_ptr) {
        __tree_3934___tree_deleter::call(&mut __tree_3934___tree_deleter::new(this as *mut allocator_b7cd), __nd);
    }
}

impl __tree_Tagged_Smi_480b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_Tagged_Smi_void_ptr) {
        __tree_Tagged_Smi_480b___tree_deleter::call(
            &mut __tree_Tagged_Smi_480b___tree_deleter::new(this as *mut allocator___tree_node_Tagged_Smi_void_ptr),
            __nd,
        );
    }
}

impl __tree_8dbe {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_InstructionOperand_void_ptr) {
        __tree_8dbe___tree_deleter::call(&mut __tree_8dbe___tree_deleter::new(this as *mut allocator_570f), __nd);
    }
}

impl __tree_d3a8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_InstructionOperand_void_ptr) {
        __tree_d3a8___tree_deleter::call(&mut __tree_d3a8___tree_deleter::new(&raw mut (*this).__node_alloc_), __nd);
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_OpIndex_void_ptr) {
        __tree_OpIndex_6ba4___tree_deleter::call(
            &mut __tree_OpIndex_6ba4___tree_deleter::new(this as *mut allocator___tree_node_OpIndex_void_ptr),
            __nd,
        );
    }
}

impl __tree_Node_ptr_6ee6 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_Node_ptr_void_ptr) {
        __tree_Node_ptr_6ee6___tree_deleter::call(&mut __tree_Node_ptr_6ee6___tree_deleter::new(this as *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr), __nd);
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_string_0721 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_usize_less_usize_allocator_usize {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_OpIndex_6ba4 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __assign_value_f56f(__lhs: *mut pair_const_i32_i32, __rhs: *const pair_const_i32_i32) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __assign_value_6571(__lhs: *mut pair_const_i32_i32, __rhs: *const pair_const_i32_i32) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __assign_value_4f12(__lhs: *mut pair_const_i32_u32, __rhs: *const pair_const_i32_u32) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __assign_value_ebc1(__lhs: *mut pair_const_u32_i32, __rhs: *const pair_const_u32_i32) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __assign_value_string_string_ref_string_0(__lhs: *mut string, __rhs: *const string) {
        string::__Cr_op_assign_string_ref_d0e05(__lhs, __rhs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e354___tree_deleter {
    pub __alloc_: *mut allocator_7a9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bb43___tree_deleter {
    pub __alloc_: *mut allocator_154b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3cda___tree_deleter {
    pub __alloc_: *mut allocator_0d14,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_BasePage_ptr_217d___tree_deleter {
    pub __alloc_: *mut allocator_1c61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f64_less_f64_allocator_f64___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_f64_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f32_less_f32_allocator_f32___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_f32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_b11c___tree_deleter {
    pub __alloc_: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_ZoneIntAllocator___tree_deleter {
    pub __alloc_: *mut ZoneAllocator___tree_node_i32_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i64_less_i64_allocator_i64___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_i64_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_isize_less_isize_allocator_isize___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_isize_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_RuneRange_8d85___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_RuneRange_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i16_less_i16_allocator_i16___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_i16_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i8_less_i8_allocator_i8___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_i8_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c771___tree_deleter {
    pub __alloc_: *mut allocator_a093,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b927___tree_deleter {
    pub __alloc_: *mut allocator_d23a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d0de___tree_deleter {
    pub __alloc_: *mut ZoneAllocator_5bdf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0a7e___tree_deleter {
    pub __alloc_: *mut allocator_e7c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5374___tree_deleter {
    pub __alloc_: *mut allocator_8295,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ec7b___tree_deleter {
    pub __alloc_: *mut allocator_c204,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7d21___tree_deleter {
    pub __alloc_: *mut allocator_0e9e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_adff___tree_deleter {
    pub __alloc_: *mut allocator_856a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_a712___tree_deleter {
    pub __alloc_: *mut allocator_c820,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f332___tree_deleter {
    pub __alloc_: *mut allocator_176d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f6fe___tree_deleter {
    pub __alloc_: *mut allocator_3e41,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e98___tree_deleter {
    pub __alloc_: *mut allocator_5891,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e42e___tree_deleter {
    pub __alloc_: *mut allocator_f882,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2456___tree_deleter {
    pub __alloc_: *mut allocator_36cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cd45___tree_deleter {
    pub __alloc_: *mut allocator_8435,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_36c3___tree_deleter {
    pub __alloc_: *mut allocator_94d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_ea3b___tree_deleter {
    pub __alloc_: *mut allocator_88eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_461a___tree_deleter {
    pub __alloc_: *mut allocator_2c6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5dee___tree_deleter {
    pub __alloc_: *mut allocator_ef4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c869___tree_deleter {
    pub __alloc_: *mut allocator_87bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8ae9___tree_deleter {
    pub __alloc_: *mut allocator_6e99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_eda1___tree_deleter {
    pub __alloc_: *mut allocator_910e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2a69___tree_deleter {
    pub __alloc_: *mut allocator_0e19,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b22f___tree_deleter {
    pub __alloc_: *mut allocator_e324,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_0721___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_string_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u8_less_u8_allocator_u8___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_u8_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u64_less_u64_allocator_u64___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_u64_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_usize_less_usize_b382___tree_deleter {
    pub __alloc_: *mut StrongRootAllocator___tree_node_usize_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u16_less_u16_allocator_u16___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_u16_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_NormalPage_ptr_d5d9___tree_deleter {
    pub __alloc_: *mut allocator_b59d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3934___tree_deleter {
    pub __alloc_: *mut allocator_b7cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Tagged_Smi_480b___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_Tagged_Smi_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8dbe___tree_deleter {
    pub __alloc_: *mut allocator_570f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d3a8___tree_deleter {
    pub __alloc_: *mut ZoneAllocator_ddaf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_OpIndex_6ba4___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_OpIndex_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Node_ptr_6ee6___tree_deleter {
    pub __alloc_:
        *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
}

impl __tree_e354___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_7a9c) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_bb43___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_154b) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_3cda___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_0d14) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_BasePage_ptr_217d___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_1c61) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_f64_less_f64_allocator_f64___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_f64_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_f32_less_f32_allocator_f32___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_f32_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_i32_less_i32_b11c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr) -> Self {
        Self { __alloc_: __alloc }
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut ZoneAllocator___tree_node_i32_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_i64_less_i64_allocator_i64___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_i64_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_isize_less_isize_allocator_isize___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_isize_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_RuneRange_8d85___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_RuneRange_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_i16_less_i16_allocator_i16___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_i16_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_i8_less_i8_allocator_i8___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_i8_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_c771___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_a093) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_b927___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_d23a) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d0de___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut ZoneAllocator_5bdf) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_0a7e___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e7c9) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_5374___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_8295) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_ec7b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_c204) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_7d21___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_0e9e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_adff___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_856a) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_a712___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_c820) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_f332___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_176d) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_f6fe___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_3e41) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_0e98___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_5891) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_e42e___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_f882) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_2456___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_36cd) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_cd45___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_8435) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_36c3___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_94d0) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_ea3b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_88eb) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_461a___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_2c6d) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_5dee___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ef4a) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_c869___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_87bb) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_8ae9___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_6e99) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_eda1___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_910e) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_2a69___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_0e19) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_b22f___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e324) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_string_0721___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_string_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_u8_less_u8_allocator_u8___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_u8_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_u64_less_u64_allocator_u64___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_u64_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_usize_less_usize_b382___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut StrongRootAllocator___tree_node_usize_void_ptr) -> Self {
        Self { __alloc_: __alloc }
    }
}

impl __tree_u16_less_u16_allocator_u16___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_u16_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_NormalPage_ptr_d5d9___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_b59d) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_3934___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_b7cd) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_Tagged_Smi_480b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_Tagged_Smi_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_8dbe___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_570f) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d3a8___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut ZoneAllocator_ddaf) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_OpIndex_6ba4___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_OpIndex_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_Node_ptr_6ee6___tree_deleter {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
    ) -> Self {
        Self { __alloc_: __alloc }
    }
}

impl __tree_e354___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_e37d) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_b5ab((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_2c66::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_b5ab(right));
    }
}

impl __tree_bb43___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_2327) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_8e5e((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_d9f6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_8e5e(right));
    }
}

impl __tree_3cda___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_const_NotAssignable_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_88f8((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_1ab6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_88f8(right));
    }
}

impl __tree_BasePage_ptr_217d___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_BasePage_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_ee0a((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4f89::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_ee0a(right));
    }
}

impl __tree_f64_less_f64_allocator_f64___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_f64_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_8d9f((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_b033::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_8d9f(right));
    }
}

impl __tree_f32_less_f32_allocator_f32___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_f32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_44fe((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_087d::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_44fe(right));
    }
}

impl __tree_i32_less_i32_b11c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_i32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f4e0((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_b004::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_f4e0(right));
    }
}

impl __tree_i32_less_i32_ZoneIntAllocator___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_i32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f4e0((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        Self::call(this, __static_fancy_pointer_cast_f4e0(right));
    }
}

impl __tree_i64_less_i64_allocator_i64___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_i64_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_510d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4237::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_510d(right));
    }
}

impl __tree_isize_less_isize_allocator_isize___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_isize_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_9403((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_21a6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_9403(right));
    }
}

impl __tree_RuneRange_8d85___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_RuneRange_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1cdb((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_72bf::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1cdb(right));
    }
}

impl __tree_i16_less_i16_allocator_i16___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_i16_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_33b7((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_60d7::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_33b7(right));
    }
}

impl __tree_i8_less_i8_allocator_i8___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_i8_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_6b4c((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_e333::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_6b4c(right));
    }
}

impl __tree_c771___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_fee5) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_d6f7((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_92f1::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_d6f7(right));
    }
}

impl __tree_b927___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_i32_string_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1a3b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_a763::destroy_pair_const_i32_string_0(
            *(*this).__alloc_,
            __tree_node___value_type_i32_string_void_ptr::__get_value(__ptr),
        );
        allocator_traits_a763::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1a3b(right));
    }
}

impl __tree_d0de___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_i32_u32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2568((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        Self::call(this, __static_fancy_pointer_cast_2568(right));
    }
}

impl __tree_0a7e___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_d46e) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_8224((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_3ac8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_8224(right));
    }
}

impl __tree_5374___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_24d6) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2363((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_289a::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_2363(right));
    }
}

impl __tree_ec7b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_caf4) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_18a9((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_7139::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_18a9(right));
    }
}

impl __tree_7d21___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_54d3) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_bed0((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_1842::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_bed0(right));
    }
}

impl __tree_adff___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_40e4) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_48d2((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_5ee9::destroy_pair_const_string_Value_0(
            *(*this).__alloc_,
            __tree_node_40e4::__get_value(__ptr),
        );
        allocator_traits_5ee9::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_48d2(right));
    }
}

impl __tree_a712___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_f348) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_62c3((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_d581::destroy_3372(*(*this).__alloc_, __tree_node_f348::__get_value(__ptr));
        allocator_traits_d581::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_62c3(right));
    }
}

impl __tree_f332___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_e372) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_4c2b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9089::destroy_f2ab(*(*this).__alloc_, __tree_node_e372::__get_value(__ptr));
        allocator_traits_9089::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_4c2b(right));
    }
}

impl __tree_f6fe___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_7ddf) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f65b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_382c::destroy_9d6f(*(*this).__alloc_, __tree_node_7ddf::__get_value(__ptr));
        allocator_traits_382c::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_f65b(right));
    }
}

impl __tree_0e98___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_8d84) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_39e2((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9a8d::destroy_c37b(*(*this).__alloc_, __tree_node_8d84::__get_value(__ptr));
        allocator_traits_9a8d::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_39e2(right));
    }
}

impl __tree_e42e___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_977d) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_c427((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_3b62::destroy_e879(*(*this).__alloc_, __tree_node_977d::__get_value(__ptr));
        allocator_traits_3b62::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_c427(right));
    }
}

impl __tree_2456___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_ce73) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_8b71((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_20f0::destroy_07cc(*(*this).__alloc_, __tree_node_ce73::__get_value(__ptr));
        allocator_traits_20f0::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_8b71(right));
    }
}

impl __tree_cd45___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_usize_bool_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3483((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_7925::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3483(right));
    }
}

impl __tree_36c3___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_1750) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_cd30((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_55f2::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_cd30(right));
    }
}

impl __tree_ea3b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_b088) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_bc0f((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9b20::destroy_pair_const_CrashKeyId_string_0(
            *(*this).__alloc_,
            __tree_node_b088::__get_value(__ptr),
        );
        allocator_traits_9b20::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_bc0f(right));
    }
}

impl __tree_461a___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_dc66) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1189((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_2ebf::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1189(right));
    }
}

impl __tree_5dee___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_1bd3) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0674((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_43be::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0674(right));
    }
}

impl __tree_c869___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_0594) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_5d6a((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_1b3c::destroy_1213(*(*this).__alloc_, __tree_node_0594::__get_value(__ptr));
        allocator_traits_1b3c::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_5d6a(right));
    }
}

impl __tree_8ae9___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_5996) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_8cd1((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_f050::destroy_1b49(*(*this).__alloc_, __tree_node_5996::__get_value(__ptr));
        allocator_traits_f050::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_8cd1(right));
    }
}

impl __tree_eda1___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_4573) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_c65e((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_69af::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_c65e(right));
    }
}

impl __tree_2a69___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_Key_Key_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_e489((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_4776::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_e489(right));
    }
}

impl __tree_b22f___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_3c58) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3fb7((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_e4ce::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3fb7(right));
    }
}

impl __tree_string_0721___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_string_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3ff5((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_5304::__Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_c7aba(
            *(*this).__alloc_,
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(__ptr),
        );
        allocator_traits_5304::__Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_068bd(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call(this, __static_fancy_pointer_cast_3ff5(right));
    }
}

impl __tree_u8_less_u8_allocator_u8___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_u8_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_e205((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_2da6::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_e205(right));
    }
}

impl __tree_u64_less_u64_allocator_u64___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_u64_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_ba79((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_41ab::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_ba79(right));
    }
}

impl __tree_usize_less_usize_b382___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_usize_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_c4a7((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_eeed::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_c4a7(right));
    }
}

impl __tree_u16_less_u16_allocator_u16___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_u16_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f300((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_87e7::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_f300(right));
    }
}

impl __tree_NormalPage_ptr_d5d9___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_NormalPage_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_368a((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_f046::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_368a(right));
    }
}

impl __tree_3934___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_PositionTableEntry_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3116((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_0a22::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3116(right));
    }
}

impl __tree_Tagged_Smi_480b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_Tagged_Smi_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_319b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4bd9::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_319b(right));
    }
}

impl __tree_8dbe___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_InstructionOperand_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1f9d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_25f8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1f9d(right));
    }
}

impl __tree_d3a8___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_InstructionOperand_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1f9d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        Self::call(this, __static_fancy_pointer_cast_1f9d(right));
    }
}

impl __tree_OpIndex_6ba4___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_OpIndex_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_d668((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_d12e::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_d668(right));
    }
}

impl __tree_Node_ptr_6ee6___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_Node_ptr_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a003((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_dd06::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a003(right));
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    // This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    // copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    // didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    // balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node_i32_void_ptr,
        __construct: __tree_i32_less_i32_allocator_i32___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_i32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_i32_void_ptr>();
        }
        let mut new_node = __tree_i32_less_i32_allocator_i32___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node_i32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_2ea0::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_f4e0((*__src).base.__left_),
                __construct,
            ),
            __tree_i32_less_i32_allocator_i32___tree_deleter::new(this as *mut allocator___tree_node_i32_void_ptr),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_f4e0((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_8cd4::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __static_fancy_pointer_cast_34f4(unique_ptr_2ea0::release(&raw mut left));
        (*new_node_ptr).__right_ = __static_fancy_pointer_cast_34f4(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_93c2(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_93c2(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
        __construct: __tree_b4ae___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>();
        }
        let mut new_node = __tree_b4ae___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_199f::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_26c9((*__src).base.__left_),
                __construct,
            ),
            __tree_b4ae___tree_deleter::new(this as *mut allocator_dba3),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_26c9((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_cba8::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ =
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                unique_ptr_199f::release(&raw mut left),
            );
        (*new_node_ptr).__right_ =
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_f246(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_f246(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
        __construct: __tree_6390___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>();
        }
        let mut new_node = __tree_6390___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_93b7::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_26c9((*__src).base.__left_),
                __construct,
            ),
            __tree_6390___tree_deleter::new(&raw mut (*this).__node_alloc_),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_26c9((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_1328::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ =
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                unique_ptr_93b7::release(&raw mut left),
            );
        (*new_node_ptr).__right_ =
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_f246(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_f246(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_u32_void_ptr,
        __construct: __tree_d0de___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>();
        }
        let mut new_node = __tree_d0de___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_i32_u32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_0901::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_2568((*__src).base.__left_),
                __construct,
            ),
            __tree_d0de___tree_deleter::new(&raw mut (*this).__node_alloc_),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_2568((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_985a::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __static_fancy_pointer_cast_e28d(unique_ptr_0901::release(&raw mut left));
        (*new_node_ptr).__right_ = __static_fancy_pointer_cast_e28d(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_9f04(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_9f04(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_u32_i32_void_ptr,
        __construct: __tree_f4a3___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_u32_i32_void_ptr>();
        }
        let mut new_node = __tree_f4a3___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_u32_i32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_730a::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_719b((*__src).base.__left_),
                __construct,
            ),
            __tree_f4a3___tree_deleter::new(this as *mut allocator_6c41),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_719b((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_a777::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __static_fancy_pointer_cast_f07b(unique_ptr_730a::release(&raw mut left));
        (*new_node_ptr).__right_ = __static_fancy_pointer_cast_f07b(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_5da7(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_5da7(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_Key_Key_void_ptr,
        __construct: __tree_2a69___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_Key_Key_void_ptr>();
        }
        let mut new_node = __tree_2a69___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_Key_Key_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_1a09::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_e489((*__src).base.__left_),
                __construct,
            ),
            __tree_2a69___tree_deleter::new(this as *mut allocator_0e19),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_e489((*__src).__right_), __construct);
        let new_node_ptr = unique_ptr_d00f::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __static_fancy_pointer_cast_ce3b(unique_ptr_1a09::release(&raw mut left));
        (*new_node_ptr).__right_ = __static_fancy_pointer_cast_ce3b(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_532d(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_532d(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node_string_void_ptr,
        __construct: __tree_string_f36e___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_string_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_string_void_ptr>();
        }
        let mut new_node = __tree_string_f36e___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_a860::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_3ff5((*__src).base.base.__left_),
                __construct,
            ),
            __tree_string_f36e___tree_deleter::__Cr_new_allocator___tree_node_string_void_ptr_ref_5935b(
                this as *mut allocator___tree_node_string_void_ptr,
            ),
        );
        let ___left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda(
            this,
            __static_fancy_pointer_cast_3ff5((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_23fa::__Cr_release_21530(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __static_fancy_pointer_cast_6ef7(unique_ptr_a860::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __static_fancy_pointer_cast_6ef7(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __static_fancy_pointer_cast_7c49(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __static_fancy_pointer_cast_7c49(new_node_ptr);
        }
        new_node_ptr
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node_i32_void_ptr,
    ) -> *mut __tree_node_i32_void_ptr {
        Self::__construct_from_tree_Lambda(
            this,
            __src,
            __tree_i32_less_i32_allocator_i32___copy_construct_tree_Lambda { this_: this },
        )
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_b4ae___copy_construct_tree_Lambda { this_: this })
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_6390___copy_construct_tree_Lambda { this_: this })
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_d0de___copy_construct_tree_Lambda { this_: this })
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_u32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_f4a3___copy_construct_tree_Lambda { this_: this })
    }
}

impl __tree_2a69 {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_Key_Key_void_ptr,
    ) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_2a69___copy_construct_tree_Lambda { this_: this })
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_string_f36e___copy_construct_tree_Lambda { this_: this })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___copy_construct_tree_Lambda {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6390___copy_construct_tree_Lambda {
    pub this_: *mut __tree_6390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2a69___copy_construct_tree_Lambda {
    pub this_: *mut __tree_2a69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f4a3___copy_construct_tree_Lambda {
    pub this_: *mut __tree_f4a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_i32_less_i32_allocator_i32___copy_construct_tree_Lambda {
    pub this_: *mut __tree_i32_less_i32_allocator_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___copy_construct_tree_Lambda {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d0de___copy_construct_tree_Lambda {
    pub this_: *mut __tree_d0de,
}

impl __tree_i32_less_i32_allocator_i32___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const i32) -> unique_ptr_8cd4 {
        __tree_i32_less_i32_allocator_i32::__construct_node_i32_ref((*this).this_, __val)
    }
}

impl __tree_b4ae___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_i32_i32) -> unique_ptr_cba8 {
        __tree_b4ae::__construct_node_pair_const_i32_i32_ref((*this).this_, __val)
    }
}

impl __tree_6390___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_i32_i32) -> unique_ptr_1328 {
        __tree_6390::__construct_node_pair_const_i32_i32_ref((*this).this_, __val)
    }
}

impl __tree_d0de___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_i32_u32) -> unique_ptr_985a {
        __tree_d0de::__construct_node_pair_const_i32_u32_ref((*this).this_, __val)
    }
}

impl __tree_f4a3___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_u32_i32) -> unique_ptr_a777 {
        __tree_f4a3::__construct_node_pair_const_u32_i32_ref((*this).this_, __val)
    }
}

impl __tree_2a69___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_Key_Key) -> unique_ptr_d00f {
        __tree_2a69::__construct_node_pair_const_Key_Key_ref((*this).this_, __val)
    }
}

impl __tree_string_f36e___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const string) -> unique_ptr_23fa {
        __tree_string_f36e::__Cr___construct_node_string_ref_string_ref_2042_7c1c1((*this).this_, __val)
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_i32_void_ptr,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
        __assign: __tree_b4ae___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_b4ae___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        if __src.is_null() {
            Self::destroy(this, __dest);
            return std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>();
        }
        __tree_b4ae___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__dest),
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__src),
        );
        (*__dest).__is_black_ = (*__src).__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.__left_.is_null() {
            (*__dest).base.__left_ = __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                Self::__assign_from_tree_Lambda_Lambda(
                    this,
                    __static_fancy_pointer_cast_26c9((*__dest).base.__left_),
                    __static_fancy_pointer_cast_26c9((*__src).base.__left_),
                    __assign,
                    __construct_subtree,
                ),
            );
        } else if !(*__src).base.__left_.is_null() {
            let new_left = __tree_b4ae___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_26c9((*__src).base.__left_),
            );
            (*__dest).base.__left_ =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(new_left);
            (*new_left).__parent_ = __static_fancy_pointer_cast_f246(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right_.is_null() {
            (*__dest).__right_ = __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                Self::__assign_from_tree_Lambda_Lambda(
                    this,
                    __static_fancy_pointer_cast_26c9((*__dest).__right_),
                    __static_fancy_pointer_cast_26c9((*__src).__right_),
                    __assign,
                    __construct_subtree,
                ),
            );
        } else if !(*__src).__right_.is_null() {
            let new_right = __tree_b4ae___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_26c9((*__src).__right_),
            );
            (*__dest).__right_ =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(new_right);
            (*new_right).__parent_ = __static_fancy_pointer_cast_f246(__dest);
        }
        __dest
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_i32_void_ptr,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
        __assign: __tree_6390___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_6390___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        if __src.is_null() {
            Self::destroy(this, __dest);
            return std::ptr::null_mut::<__tree_node___value_type_i32_i32_void_ptr>();
        }
        __tree_6390___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__dest),
            __tree_node___value_type_i32_i32_void_ptr::__get_value(__src),
        );
        (*__dest).__is_black_ = (*__src).__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.__left_.is_null() {
            (*__dest).base.__left_ = __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                Self::__assign_from_tree_Lambda_Lambda(
                    this,
                    __static_fancy_pointer_cast_26c9((*__dest).base.__left_),
                    __static_fancy_pointer_cast_26c9((*__src).base.__left_),
                    __assign,
                    __construct_subtree,
                ),
            );
        } else if !(*__src).base.__left_.is_null() {
            let new_left = __tree_6390___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_26c9((*__src).base.__left_),
            );
            (*__dest).base.__left_ =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(new_left);
            (*new_left).__parent_ = __static_fancy_pointer_cast_f246(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right_.is_null() {
            (*__dest).__right_ = __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                Self::__assign_from_tree_Lambda_Lambda(
                    this,
                    __static_fancy_pointer_cast_26c9((*__dest).__right_),
                    __static_fancy_pointer_cast_26c9((*__src).__right_),
                    __assign,
                    __construct_subtree,
                ),
            );
        } else if !(*__src).__right_.is_null() {
            let new_right = __tree_6390___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_26c9((*__src).__right_),
            );
            (*__dest).__right_ =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(new_right);
            (*new_right).__parent_ = __static_fancy_pointer_cast_f246(__dest);
        }
        __dest
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_u32_void_ptr,
        __src: *mut __tree_node___value_type_i32_u32_void_ptr,
        __assign: __tree_d0de___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_d0de___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        if __src.is_null() {
            Self::destroy(this, __dest);
            return std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>();
        }
        __tree_d0de___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node___value_type_i32_u32_void_ptr::__get_value(__dest),
            __tree_node___value_type_i32_u32_void_ptr::__get_value(__src),
        );
        (*__dest).__is_black_ = (*__src).__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.__left_.is_null() {
            (*__dest).base.__left_ = __static_fancy_pointer_cast_e28d(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_2568((*__dest).base.__left_),
                __static_fancy_pointer_cast_2568((*__src).base.__left_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__left_.is_null() {
            let new_left = __tree_d0de___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_2568((*__src).base.__left_),
            );
            (*__dest).base.__left_ = __static_fancy_pointer_cast_e28d(new_left);
            (*new_left).__parent_ = __static_fancy_pointer_cast_9f04(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right_.is_null() {
            (*__dest).__right_ = __static_fancy_pointer_cast_e28d(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_2568((*__dest).__right_),
                __static_fancy_pointer_cast_2568((*__src).__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right_.is_null() {
            let new_right = __tree_d0de___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_2568((*__src).__right_),
            );
            (*__dest).__right_ = __static_fancy_pointer_cast_e28d(new_right);
            (*new_right).__parent_ = __static_fancy_pointer_cast_9f04(__dest);
        }
        __dest
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_u32_i32_void_ptr,
        __src: *mut __tree_node___value_type_u32_i32_void_ptr,
        __assign: __tree_f4a3___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_f4a3___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        if __src.is_null() {
            Self::destroy(this, __dest);
            return std::ptr::null_mut::<__tree_node___value_type_u32_i32_void_ptr>();
        }
        __tree_f4a3___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node___value_type_u32_i32_void_ptr::__get_value(__dest),
            __tree_node___value_type_u32_i32_void_ptr::__get_value(__src),
        );
        (*__dest).__is_black_ = (*__src).__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.__left_.is_null() {
            (*__dest).base.__left_ = __static_fancy_pointer_cast_f07b(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_719b((*__dest).base.__left_),
                __static_fancy_pointer_cast_719b((*__src).base.__left_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__left_.is_null() {
            let new_left = __tree_f4a3___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_719b((*__src).base.__left_),
            );
            (*__dest).base.__left_ = __static_fancy_pointer_cast_f07b(new_left);
            (*new_left).__parent_ = __static_fancy_pointer_cast_5da7(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).__right_.is_null() {
            (*__dest).__right_ = __static_fancy_pointer_cast_f07b(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_719b((*__dest).__right_),
                __static_fancy_pointer_cast_719b((*__src).__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).__right_.is_null() {
            let new_right = __tree_f4a3___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_719b((*__src).__right_),
            );
            (*__dest).__right_ = __static_fancy_pointer_cast_f07b(new_right);
            (*new_right).__parent_ = __static_fancy_pointer_cast_5da7(__dest);
        }
        __dest
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node_string_void_ptr,
        __src: *mut __tree_node_string_void_ptr,
        __assign: __tree_string_f36e___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_string_f36e___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node_string_void_ptr {
        if __src.is_null() {
            Self::__Cr_destroy___tree_node_string_void_ptr_ptr_be93a(this, __dest);
            return std::ptr::null_mut::<__tree_node_string_void_ptr>();
        }
        __tree_string_f36e___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(__dest),
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(__src),
        );
        (*__dest).base.__is_black_ = (*__src).base.__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.base.__left_.is_null() {
            (*__dest).base.base.__left_ = __static_fancy_pointer_cast_6ef7(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_3ff5((*__dest).base.base.__left_),
                __static_fancy_pointer_cast_3ff5((*__src).base.base.__left_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.base.__left_.is_null() {
            let new_left = __tree_string_f36e___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_3ff5((*__src).base.base.__left_),
            );
            (*__dest).base.base.__left_ = __static_fancy_pointer_cast_6ef7(new_left);
            (*new_left).base.__parent_ = __static_fancy_pointer_cast_7c49(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).base.__right_.is_null() {
            (*__dest).base.__right_ = __static_fancy_pointer_cast_6ef7(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_3ff5((*__dest).base.__right_),
                __static_fancy_pointer_cast_3ff5((*__src).base.__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__right_.is_null() {
            let new_right = __tree_string_f36e___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_3ff5((*__src).base.__right_),
            );
            (*__dest).base.__right_ = __static_fancy_pointer_cast_6ef7(new_right);
            (*new_right).base.__parent_ = __static_fancy_pointer_cast_7c49(__dest);
        }
        __dest
    }
}

impl __tree_b4ae {
    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_i32_void_ptr,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_b4ae___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_b4ae___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

impl __tree_6390 {
    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_i32_void_ptr,
        __src: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_6390___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_6390___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

impl __tree_d0de {
    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_i32_u32_void_ptr,
        __src: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_d0de___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_d0de___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

impl __tree_f4a3 {
    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node___value_type_u32_i32_void_ptr,
        __src: *mut __tree_node___value_type_u32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_f4a3___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_f4a3___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

impl __tree_string_f36e {
    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node_string_void_ptr,
        __src: *mut __tree_node_string_void_ptr,
    ) -> *mut __tree_node_string_void_ptr {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_string_f36e___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_string_f36e___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6390___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d0de___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f4a3___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

impl __tree_b4ae___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *mut pair_const_i32_i32, __rhs: *const pair_const_i32_i32) {
        __tree_b4ae::__assign_value_f56f(__lhs, __rhs);
    }
}

impl __tree_6390___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *mut pair_const_i32_i32, __rhs: *const pair_const_i32_i32) {
        __tree_6390::__assign_value_6571(__lhs, __rhs);
    }
}

impl __tree_d0de___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *mut pair_const_i32_u32, __rhs: *const pair_const_i32_u32) {
        __tree_d0de::__assign_value_4f12(__lhs, __rhs);
    }
}

impl __tree_f4a3___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *mut pair_const_u32_i32, __rhs: *const pair_const_u32_i32) {
        __tree_f4a3::__assign_value_ebc1(__lhs, __rhs);
    }
}

impl __tree_string_f36e___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *mut string, __rhs: *const string) {
        __tree_string_f36e::__assign_value_string_string_ref_string_0(__lhs, __rhs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_f36e___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_string_f36e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6390___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_6390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f4a3___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_f4a3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b4ae___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d0de___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_d0de,
}

impl __tree_b4ae___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __nd: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        __tree_b4ae::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_6390___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __nd: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        __tree_6390::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_d0de___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __nd: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __tree_d0de::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_f4a3___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __nd: *mut __tree_node___value_type_u32_i32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_i32_void_ptr {
        __tree_f4a3::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_string_f36e___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(this: *const Self, __nd: *mut __tree_node_string_void_ptr) -> *mut __tree_node_string_void_ptr {
        __tree_string_f36e::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_b4ae {
    pub unsafe fn __Cr_op_assign___tree_b4ae_ref_e50a7(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_i32_pair_const_i32_i32_less_i32::__Cr_op_assign___map_value_compare_i32_pair_const_i32_i32_less_c4e6c(Self::value_comp(this), *Self::value_comp_const(__t));
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    Self::__copy_assign_tree(this, Self::__root(this), Self::__root(__t)),
                );
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    Self::__copy_construct_tree(this, Self::__root(__t)),
                );
            if !Self::__root(this).is_null() {
                (*Self::__root(this)).__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__end_node(this)).__left_,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }
}

impl __tree_6390 {
    pub unsafe fn op_assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_i32_pair_const_i32_i32_less_i32::__Cr_op_assign___map_value_compare_i32_pair_const_i32_i32_less_c4e6c(Self::value_comp(this), *Self::value_comp_const(__t));
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    Self::__copy_assign_tree(this, Self::__root(this), Self::__root(__t)),
                );
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(
                    Self::__copy_construct_tree(this, Self::__root(__t)),
                );
            if !Self::__root(this).is_null() {
                (*Self::__root(this)).__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__end_node(this)).__left_,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }
}

impl __tree_d0de {
    pub unsafe fn op_assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_i32_pair_const_i32_u32_less_i32::op_assign(
            Self::value_comp(this),
            *Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_e28d(Self::__copy_assign_tree(this, Self::__root(this), Self::__root(__t)));
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_e28d(Self::__copy_construct_tree(this, Self::__root(__t)));
            if !Self::__root(this).is_null() {
                (*Self::__root(this)).__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__end_node(this)).__left_,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }
}

impl __tree_f4a3 {
    pub unsafe fn op_assign(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_u32_pair_const_u32_i32_less_u32::op_assign(
            Self::value_comp(this),
            *Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_f07b(Self::__copy_assign_tree(this, Self::__root(this), Self::__root(__t)));
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_f07b(Self::__copy_construct_tree(this, Self::__root(__t)));
            if !Self::__root(this).is_null() {
                (*Self::__root(this)).__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__end_node(this)).__left_,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }
}

impl __tree_string_f36e {
    pub unsafe fn __Cr_op_assign___tree_string_f36e_ref_91927(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        less_string::__Cr_op_assign_less_string_ref_42fd2(
            Self::__Cr_value_comp_3154e(this),
            *Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__Cr___root_ptr_const_6679a(this) = __static_fancy_pointer_cast_6ef7(Self::__copy_assign_tree(
                this,
                Self::__Cr___root_const_0bc88(this),
                Self::__Cr___root_const_0bc88(__t),
            ));
        } else {
            *Self::__Cr___root_ptr_const_6679a(this) =
                __static_fancy_pointer_cast_6ef7(Self::__copy_construct_tree(this, Self::__Cr___root_const_0bc88(__t)));
            if !Self::__Cr___root_const_0bc88(this).is_null() {
                (*Self::__Cr___root_const_0bc88(this)).base.__parent_ = Self::__Cr___end_node_2abc7(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__Cr___end_node_2abc7(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__Cr___end_node_2abc7(this)).__left_,
            ))
        } else {
            Self::__Cr___end_node_2abc7(this)
        };
        (*this).__size_ = Self::__Cr_size_const_31b3e(__t);
        this
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __Cr_ctor___tree_i32_less_i32_allocator_i32_ref_2f548(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        _ = allocator_traits_0544::select_on_container_copy_construction_5a13(*Self::__node_alloc_const(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast_34f4(Self::__copy_construct_tree(this, Self::__root(__t)));
        (*Self::__root(this)).__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
        ));
        (*this).__size_ = Self::size(__t);
    }
}

impl __tree_2a69 {
    pub unsafe fn ctor(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        _ = allocator_traits_4776::select_on_container_copy_construction_8422(*Self::__node_alloc_const(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast_ce3b(Self::__copy_construct_tree(this, Self::__root(__t)));
        (*Self::__root(this)).__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
        ));
        (*this).__size_ = Self::size(__t);
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __Cr_ctor___tree_i32_less_i32_allocator_i32_ref_cec6c(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_b4ae {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_adff {
    pub unsafe fn ctor(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn __Cr_ctor___tree_usize_less_usize_allocator_usize_ref_0fb6c(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_OpIndex_6ba4 {
    pub unsafe fn ctor___tree_OpIndex_6ba4_ref(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_void_ptr_60f7 {
    pub unsafe fn ctor___tree_void_ptr_60f7_ref(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_b4ae {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_26c9((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_i32_pair_const_i32_i32_less_i32::__Cr_op_assign___map_value_compare_i32_pair_const_i32_i32_less_732a6(this as *mut __map_value_compare_i32_pair_const_i32_i32_less_i32, *(__t as *mut __map_value_compare_i32_pair_const_i32_i32_less_i32));
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_string_0721 {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_3ff5((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_c4a7((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        less_usize::op_assign(this as *mut less_usize, *(__t as *mut less_usize));
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_OpIndex_6ba4 {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_d668((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        less_OpIndex::op_assign(this as *mut less_OpIndex, *(__t as *mut less_OpIndex));
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_a712 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_f332 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_f6fe {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_0e98 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_ea3b {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }

    // Find upper_bound place to insert
    // Set __parent to parent of null leaf
    // Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const pair_const_CrashKeyId_string,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(__v, __tree_node_b088::__get_value(nd)) {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __static_fancy_pointer_cast_bc0f((*nd).base.base.__left_);
                    } else {
                        *__parent = __static_fancy_pointer_cast_a569(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __static_fancy_pointer_cast_bc0f((*nd).base.__right_);
                } else {
                    *__parent = __static_fancy_pointer_cast_a569(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __v: *const *mut crate::src::compiler::node::Node,
    ) -> *mut *mut __tree_node_base_void_ptr {
        let mut nd = Self::__root(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this))
                    .call(*__v, *crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(nd))
                {
                    if !(*nd).base.base.__left_.is_null() {
                        nd = __static_fancy_pointer_cast_05ac((*nd).base.base.__left_);
                    } else {
                        *__parent = __static_fancy_pointer_cast_0550(nd);
                        return &raw mut (**__parent).__left_;
                    }
                } else if !(*nd).base.__right_.is_null() {
                    nd = __static_fancy_pointer_cast_05ac((*nd).base.__right_);
                } else {
                    *__parent = __static_fancy_pointer_cast_0550(nd);
                    return &raw mut (*nd).base.__right_;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left_
    }
}

impl __tree_e354 {
    pub unsafe fn __find_equal_const_CopyAssignable_ptr(
        this: *mut Self,
        __v: *const *const CopyAssignable,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_f990(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_fa59::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_fa59::call(
                &raw const comp,
                __v,
                __tree_node_e37d::__get_value(nd),
            );
            if __lazy_compare_result_less_43ee::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7239(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_b5ab((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_43ee::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7239(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_b5ab((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_7239(nd), node_ptr);
            }
        }
    }
}

impl __tree_bb43 {
    pub unsafe fn __find_equal_const_MoveAssignable_ptr(
        this: *mut Self,
        __v: *const *const MoveAssignable,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_13b0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_14c9::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_14c9::call(
                &raw const comp,
                __v,
                __tree_node_2327::__get_value(nd),
            );
            if __lazy_compare_result_less_bcaf::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c5dd(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8e5e((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_bcaf::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c5dd(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8e5e((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c5dd(nd), node_ptr);
            }
        }
    }
}

impl __tree_3cda {
    pub unsafe fn __find_equal_const_NotAssignable_ptr(this: *mut Self, __v: *const *const NotAssignable) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_c22e(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_62b7::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_62b7::call(
                &raw const comp,
                __v,
                __tree_node_const_NotAssignable_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_5673::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_0154(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_88f8((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_5673::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_0154(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_88f8((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_0154(nd), node_ptr);
            }
        }
    }
}

impl __tree_BasePage_ptr_217d {
    pub unsafe fn __find_equal_BasePage_ptr(this: *mut Self, __v: *const *mut BasePage) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_BasePage_ptr_less_BasePage_ptr_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr::call(
                &raw const comp,
                __v,
                __tree_node_BasePage_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_BasePage_ptr_BasePage_ptr::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c6fd(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ee0a((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_BasePage_ptr_BasePage_ptr::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c6fd(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ee0a((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c6fd(nd), node_ptr);
            }
        }
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    pub unsafe fn __find_equal_f64(this: *mut Self, __v: *const f64) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_f64_less_f64_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_f64_f64::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_f64_f64::call(*__v, *__tree_node_f64_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d28b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8d9f((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d28b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8d9f((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d28b(nd), node_ptr);
            }
        }
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    pub unsafe fn __find_equal_f32(this: *mut Self, __v: *const f32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_f32_less_f32_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_f32_f32::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_f32_f32::call(*__v, *__tree_node_f32_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_87d9(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_44fe((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_87d9(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_44fe((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_87d9(nd), node_ptr);
            }
        }
    }
}

impl __tree_i32_less_i32_b11c {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_less_i32_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_i32_i32::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_i32_i32::call(*__v, *__tree_node_i32_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_93c2(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_f4e0((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_93c2(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_f4e0((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_93c2(nd), node_ptr);
            }
        }
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    pub unsafe fn __find_equal_i64(this: *mut Self, __v: *const i64) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i64_less_i64_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_i64_i64::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_i64_i64::call(*__v, *__tree_node_i64_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5101(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_510d((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5101(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_510d((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5101(nd), node_ptr);
            }
        }
    }
}

impl __tree_isize_less_isize_allocator_isize {
    pub unsafe fn __find_equal_isize(this: *mut Self, __v: *const isize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_isize_less_isize_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_isize_isize::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_isize_isize::call(
                *__v,
                *__tree_node_isize_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3aad(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_9403((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3aad(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_9403((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3aad(nd), node_ptr);
            }
        }
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn __find_equal_RuneRange(this: *mut Self, __v: *const RuneRange) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut RuneRangeLess = __as_transparent_RuneRange_RuneRangeLess_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_RuneRangeLess_775d::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_RuneRangeLess_775d::call(
                &raw const comp,
                __v,
                __tree_node_RuneRange_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_RuneRangeLess_df6c::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8162(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_1cdb((*nd).base.__left_);
            } else if __lazy_compare_result_RuneRangeLess_df6c::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8162(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_1cdb((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8162(nd), node_ptr);
            }
        }
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    pub unsafe fn __find_equal_i16(this: *mut Self, __v: *const i16) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i16_less_i16_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_i16_i16::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_i16_i16::call(*__v, *__tree_node_i16_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_cc31(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_33b7((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_cc31(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_33b7((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_cc31(nd), node_ptr);
            }
        }
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    pub unsafe fn __find_equal_i8(this: *mut Self, __v: *const i8) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i8_less_i8_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_i8_i8::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_i8_i8::call(*__v, *__tree_node_i8_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c72a(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_6b4c((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c72a(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_6b4c((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c72a(nd), node_ptr);
            }
        }
    }
}

impl __tree_b927 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_2ed3(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_17ed::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_17ed::call(
                &raw const comp,
                *__v,
                __tree_node___value_type_i32_string_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a71e(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_1a3b((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a71e(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_1a3b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_a71e(nd), node_ptr);
            }
        }
    }
}

impl __tree_d0de {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_5aac(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_cedc::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_cedc::call(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_u32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_2568((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_2568((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), node_ptr);
            }
        }
    }
}

impl __tree_0a7e {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_ac92(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5a9e::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_5a9e::call(&raw const comp, *__v, __tree_node_d46e::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d87a(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_8224((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d87a(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_8224((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d87a(nd), node_ptr);
            }
        }
    }
}

impl __tree_5374 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_2623(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_a161::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a161::call(&raw const comp, *__v, *__tree_node_24d6::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3e70(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_2363((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3e70(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_2363((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3e70(nd), node_ptr);
            }
        }
    }
}

impl __tree_ec7b {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_502a(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_99e1::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_99e1::call(&raw const comp, *__v, __tree_node_caf4::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_45f4(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_18a9((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_45f4(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_18a9((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_45f4(nd), node_ptr);
            }
        }
    }
}

impl __tree_7d21 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_3ba7(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_8060::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_8060::call(&raw const comp, *__v, *__tree_node_54d3::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8cba(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_bed0((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8cba(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_bed0((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8cba(nd), node_ptr);
            }
        }
    }
}

impl __tree_adff {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_1cf4(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_d5cd::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_d5cd::call(&raw const comp, __v, __tree_node_40e4::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ad2d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_48d2((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ad2d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_48d2((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_ad2d(nd), node_ptr);
            }
        }
    }
}

impl __tree_dd3b {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_b2d2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_dd60::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_dd60::call(
                &raw const comp,
                __v,
                __tree_node___value_type_string_i32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0c50((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e9d6(nd), node_ptr);
            }
        }
    }
}

impl __tree_a712 {
    pub unsafe fn __find_equal_const_i8_ptr(this: *mut Self, __v: *const *const i8) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_ed42(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_09de::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_09de::call(&raw const comp, *__v, __tree_node_f348::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_62c3((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_62c3((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_ed42(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_30fb::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_30fb::call(&raw const comp, __v, __tree_node_f348::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_62c3((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_62c3((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c78f(nd), node_ptr);
            }
        }
    }
}

impl __tree_f332 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_e249(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7f9b::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7f9b::call(&raw const comp, __v, __tree_node_e372::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4792(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_4c2b((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4792(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_4c2b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_4792(nd), node_ptr);
            }
        }
    }
}

impl __tree_f6fe {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_8cd9(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_520e::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_520e::call(&raw const comp, __v, __tree_node_7ddf::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9eb7(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_f65b((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9eb7(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_f65b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_9eb7(nd), node_ptr);
            }
        }
    }
}

impl __tree_0e98 {
    pub unsafe fn __find_equal_i8_array(this: *mut Self, __v: *const [i8; 9]) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_eafb(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_5531::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_5531::call(&raw const comp, __v, __tree_node_8d84::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_39e2((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_39e2((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_eafb(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_d5f9::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_d5f9::call(&raw const comp, __v, __tree_node_8d84::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_39e2((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_39e2((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_64d8(nd), node_ptr);
            }
        }
    }
}

impl __tree_e42e {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_b2a3(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_1639::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_1639::call(&raw const comp, __v, __tree_node_977d::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b516(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_c427((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b516(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_c427((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_b516(nd), node_ptr);
            }
        }
    }
}

impl __tree_5310 {
    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_ad1ae(
        this: *mut Self,
        __v: *const [i8; 19],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_6f09::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_6f09::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_bec2b(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_7c53c(
        this: *mut Self,
        __v: *const [i8; 23],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_f4ef::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_f4ef::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_bec2b(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_fc6d5(
        this: *mut Self,
        __v: *const [i8; 3],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_6551::__Cr_new___map_value_compare_string_5280_ref_4f48d(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6551::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_8be4d(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_bec2b(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_f085f(
        this: *mut Self,
        __v: *const [i8; 4],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_a800::__Cr_new___map_value_compare_string_5280_ref_f8611(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a800::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_b0d1d(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_bec2b(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_1cb37(
        this: *mut Self,
        __v: *const [i8; 5],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_225d::__Cr_new___map_value_compare_string_5280_ref_10536(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_225d::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_4daa1(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_bec2b(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_5428a(
        this: *mut Self,
        __v: *const [i8; 6],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_4701::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_4701::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_bec2b(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_15849(
        this: *mut Self,
        __v: *const [i8; 7],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_17bf::__Cr_new___map_value_compare_string_5280_ref_bec8c(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_17bf::__Cr_call_i8_array_ref_pair_const_string_JsonValue_ref_co_1a70f(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_bec2b(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_ef6f9(
        this: *mut Self,
        __v: *const [i8; 8],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_78b1::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_78b1::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_bec2b(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_i8_array_i8_array_ref_1944_80185(
        this: *mut Self,
        __v: *const [i8; 9],
    ) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_ee97::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_ee97::call(
                &raw const comp,
                __v,
                __tree_node_c7d7::__Cr___get_value_bec2b(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __Cr___find_equal_string_string_ref_1944_db4f1(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__Cr___root_const_33394(this);
        if nd.is_null() {
            let end = Self::__Cr___end_node_f027d(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__Cr___root_ptr_const_9d21c(this);
        let transparent = __as_transparent_string_c269(*Self::__Cr_value_comp_2a7c4(this));
        let comp = __lazy_synth_three_way_comparator_6ea1::__Cr_new___map_value_compare_string_5280_ref_fcc77(
            &raw const transparent,
        );
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6ea1::__Cr_call_string_ref_pair_const_string_JsonValue_ref_cons_9badd(
                    &raw const comp,
                    __v,
                    __tree_node_c7d7::__Cr___get_value_bec2b(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7543((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5c1a(nd), node_ptr);
            }
        }
    }
}

impl __tree_2456 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_8d4a(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_01d1::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_01d1::call(&raw const comp, __v, __tree_node_ce73::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_2f0b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8b71((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_2f0b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8b71((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_2f0b(nd), node_ptr);
            }
        }
    }
}

impl __tree_cd45 {
    pub unsafe fn __find_equal_usize(this: *mut Self, __v: *const usize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_usize_35c9(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_4ab9::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_4ab9::call(
                &raw const comp,
                *__v,
                *__tree_node___value_type_usize_bool_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b85f(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3483((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b85f(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3483((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_b85f(nd), node_ptr);
            }
        }
    }
}

impl __tree_36c3 {
    pub unsafe fn __find_equal_usize(this: *mut Self, __v: *const usize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_usize_1b90(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9fa7::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_9fa7::call(&raw const comp, *__v, __tree_node_1750::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8b2d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_cd30((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8b2d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_cd30((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8b2d(nd), node_ptr);
            }
        }
    }
}

impl __tree_461a {
    pub unsafe fn __find_equal_UseCounterFeature(this: *mut Self, __v: *const Isolate_UseCounterFeature) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_65cf(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_a6eb::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a6eb::call(&raw const comp, __v, __tree_node_dc66::__get_value(nd));
            if __lazy_compare_result_less_0e11::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d407(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_1189((*nd).base.__left_);
            } else if __lazy_compare_result_less_0e11::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d407(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_1189((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d407(nd), node_ptr);
            }
        }
    }
}

impl __tree_5dee {
    pub unsafe fn __find_equal_MachineRepresentation(this: *mut Self, __v: *const MachineRepresentation) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_0133(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_b5b6::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_b5b6::call(&raw const comp, __v, __tree_node_1bd3::__get_value(nd));
            if __lazy_compare_result_less_8df6::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_592d(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_0674((*nd).base.__left_);
            } else if __lazy_compare_result_less_8df6::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_592d(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_0674((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_592d(nd), node_ptr);
            }
        }
    }
}

impl __tree_c869 {
    pub unsafe fn __find_equal_MachineRepresentation(this: *mut Self, __v: *const MachineRepresentation) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_335a(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_2194::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_2194::call(&raw const comp, __v, __tree_node_0594::__get_value(nd));
            if __lazy_compare_result_less_8df6::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a8b4(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_5d6a((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_8df6::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a8b4(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_5d6a((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_a8b4(nd), node_ptr);
            }
        }
    }
}

impl __tree_8ae9 {
    pub unsafe fn __find_equal_MachineRepresentation(this: *mut Self, __v: *const MachineRepresentation) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_2e59(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_75f2::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_75f2::call(&raw const comp, __v, __tree_node_5996::__get_value(nd));
            if __lazy_compare_result_less_8df6::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d797(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8cd1((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_8df6::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d797(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8cd1((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d797(nd), node_ptr);
            }
        }
    }
}

impl __tree_eda1 {
    pub unsafe fn __find_equal_InstructionOperand(this: *mut Self, __v: *const InstructionOperand) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_7acf = __as_transparent_e924(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_dc40::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_dc40::call(&raw const comp, __v, __tree_node_4573::__get_value(nd));
            if __lazy_compare_result_1dce::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_060b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_c65e((*nd).base.base.__left_);
            } else if __lazy_compare_result_1dce::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_060b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_c65e((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_060b(nd), node_ptr);
            }
        }
    }
}

impl __tree_2a69 {
    pub unsafe fn __find_equal_Key(this: *mut Self, __v: *const InterpreterState_Key) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_Key_b5a3(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9876::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_9876::call(
                &raw const comp,
                __v,
                __tree_node___value_type_Key_Key_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_Key_Key::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_532d(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_e489((*nd).base.__left_);
            } else if __lazy_compare_result_less_Key_Key::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_532d(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_e489((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_532d(nd), node_ptr);
            }
        }
    }
}

impl __tree_b22f {
    pub unsafe fn __find_equal_ShuffleKey(this: *mut Self, __v: *const ShuffleKey) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_ShuffleKey_aff0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_3cb9::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_3cb9::call(&raw const comp, __v, __tree_node_3c58::__get_value(nd));
            if __lazy_compare_result_less_ShuffleKey_ShuffleKey::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_f7fc(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_3fb7((*nd).base.__left_);
            } else if __lazy_compare_result_less_ShuffleKey_ShuffleKey::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_f7fc(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_3fb7((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_f7fc(nd), node_ptr);
            }
        }
    }
}

impl __tree_string_0721 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut Prefilter_LengthThenLex = __as_transparent_string_LengthThenLex_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_LengthThenLex_string_string::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_LengthThenLex_string_string::call(
                &raw const comp,
                __v,
                __tree_node_string_void_ptr::__Cr___get_value_b1d25(nd),
            );
            if __lazy_compare_result_LengthThenLex_string_string::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3ff5((*nd).base.base.__left_);
            } else if __lazy_compare_result_LengthThenLex_string_string::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3ff5((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), node_ptr);
            }
        }
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    pub unsafe fn __find_equal_u8(this: *mut Self, __v: *const u8) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_u8_less_u8_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_u8_u8::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_u8_u8::call(*__v, *__tree_node_u8_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1b63(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_e205((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1b63(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_e205((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_1b63(nd), node_ptr);
            }
        }
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    pub unsafe fn __find_equal_u64(this: *mut Self, __v: *const u64) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_u64_less_u64_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_u64_u64::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_u64_u64::call(*__v, *__tree_node_u64_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b288(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ba79((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_b288(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ba79((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_b288(nd), node_ptr);
            }
        }
    }
}

impl __tree_usize_less_usize_b382 {
    pub unsafe fn __find_equal_usize(this: *mut Self, __v: *const usize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_usize_less_usize_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_usize_usize::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_usize_usize::call(
                *__v,
                *__tree_node_usize_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_2d61(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_c4a7((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_2d61(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_c4a7((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_2d61(nd), node_ptr);
            }
        }
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    pub unsafe fn __find_equal_u16(this: *mut Self, __v: *const u16) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_u16_less_u16_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_u16_u16::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_less_u16_u16::call(*__v, *__tree_node_u16_void_ptr::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9205(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_f300((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9205(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_f300((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_9205(nd), node_ptr);
            }
        }
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    pub unsafe fn __find_equal_NormalPage_ptr(this: *mut Self, __v: *const *mut NormalPage) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_NormalPage_ptr_bd2d(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_7ec4::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_7ec4::call(
                &raw const comp,
                __v,
                __tree_node_NormalPage_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_7ab0::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1869(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_368a((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_7ab0::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1869(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_368a((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_1869(nd), node_ptr);
            }
        }
    }
}

impl __tree_3934 {
    pub unsafe fn __find_equal_PositionTableEntry(this: *mut Self, __v: *const PositionTableEntry) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut PositionTableEntryComparer = __as_transparent_5d57(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_affc::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_affc::call(
                &raw const comp,
                __v,
                __tree_node_PositionTableEntry_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_2779::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a177(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3116((*nd).base.base.__left_);
            } else if __lazy_compare_result_2779::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_a177(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3116((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_a177(nd), node_ptr);
            }
        }
    }
}

impl __tree_Tagged_Smi_480b {
    pub unsafe fn __find_equal_Tagged_Smi(this: *mut Self, __v: *const Tagged_Smi) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_Tagged_Smi_less_Tagged_Smi_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi::call(
                &raw const comp,
                __v,
                __tree_node_Tagged_Smi_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_Tagged_Smi_Tagged_Smi::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4698(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_319b((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_Tagged_Smi_Tagged_Smi::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4698(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_319b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_4698(nd), node_ptr);
            }
        }
    }
}

impl __tree_8dbe {
    pub unsafe fn __find_equal_InstructionOperand(this: *mut Self, __v: *const InstructionOperand) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut CompareOperandModuloType = __as_transparent_799c(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_a594::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_a594::call(
                &raw const comp,
                __v,
                __tree_node_InstructionOperand_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_1dce::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3cfd(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_1f9d((*nd).base.base.__left_);
            } else if __lazy_compare_result_1dce::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3cfd(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_1f9d((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3cfd(nd), node_ptr);
            }
        }
    }
}

impl __tree_OpIndex_6ba4 {
    pub unsafe fn __find_equal_OpIndex(this: *mut Self, __v: *const OpIndex) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_OpIndex_less_OpIndex_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::call(
                &raw const comp,
                __v,
                __tree_node_OpIndex_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_OpIndex_OpIndex::__less(&raw const comp_res) {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4428(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_d668((*nd).base.__left_);
            } else if __lazy_compare_result_less_OpIndex_OpIndex::__greater(&raw const comp_res) {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_4428(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_d668((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_4428(nd), node_ptr);
            }
        }
    }
}

impl __tree_Node_ptr_6ee6 {
    pub unsafe fn __find_equal_Node_ptr(this: *mut Self, __v: *const *mut Node) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_Node_ptr_less_Node_ptr_0(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
                &raw const comp,
                __v,
                __tree_node_Node_ptr_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_less_Node_ptr_Node_ptr::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ce96(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a003((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_Node_ptr_Node_ptr::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ce96(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a003((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_ce96(nd), node_ptr);
            }
        }
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __find_equal_i32___tree_const_iterator_i32_50d3(
        this: *mut Self,
        __hint: __tree_const_iterator_i32_50d3,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const i32,
    ) -> pair_552f {
        if op_eq___tree_const_iterator_i32_50d3_ref(__hint, __tree_const_iterator_i32_50d3::new(Self::end(this)))
            || (*Self::value_comp(this)).__Cr_call_i32_ref_i32_ref_const_d4e36(
                *__v,
                *__tree_const_iterator_i32_50d3::op_deref(&raw const __hint),
            )
        {
            // __v < *__hint
            let mut prior = __hint;
            if op_eq___tree_const_iterator_i32_50d3_ref(prior, __tree_const_iterator_i32_50d3::new(Self::begin(this)))
                || {
                    let this_2 = Self::value_comp(this) as *const less_i32;
                    let p_3 = __tree_const_iterator_i32_50d3::op_deref(__tree_const_iterator_i32_50d3::op_dec(
                        &raw mut prior,
                    ));
                    (*this_2).__Cr_call_i32_ref_i32_ref_const_d4e36(*p_3, *__v)
                }
            {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair_552f::new_3fdd(__hint.__ptr_, &raw mut (*__hint.__ptr_).__left_);
                }
                return pair_552f::new_3fdd(
                    prior.__ptr_,
                    &raw mut (*__static_fancy_pointer_cast_d8f7(prior.__ptr_)).__right_,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_i32(this, __v);
        }
        if (*Self::value_comp(this))
            .__Cr_call_i32_ref_i32_ref_const_d4e36(*__tree_const_iterator_i32_50d3::op_deref(&raw const __hint), *__v)
        {
            // *__hint < __v
            let next = next_95fa(__hint, 1);
            if op_eq___tree_const_iterator_i32_50d3_ref(next, __tree_const_iterator_i32_50d3::new(Self::end(this)))
                || (*Self::value_comp(this)).__Cr_call_i32_ref_i32_ref_const_d4e36(
                    *__v,
                    *__tree_const_iterator_i32_50d3::op_deref(&raw const next),
                )
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_i32_50d3::__get_np(&raw const __hint)).__right_.is_null() {
                    return pair_552f::new_3fdd(
                        __hint.__ptr_,
                        &raw mut (*__static_fancy_pointer_cast_d8f7(__hint.__ptr_)).__right_,
                    );
                }
                return pair_552f::new_3fdd(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_i32(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast_6bf3(__hint.__ptr_);
        pair_552f::new_3fdd(__hint.__ptr_, __dummy)
    }
}

impl __tree_adff {
    pub unsafe fn __find_equal_string___tree_const_iterator_6732(
        this: *mut Self,
        __hint: __tree_const_iterator_6732,
        __dummy: *mut *mut __tree_node_base_void_ptr,
        __v: *const string,
    ) -> pair_552f {
        if op_eq___tree_const_iterator_6732_ref(__hint, __tree_const_iterator_6732::new(Self::end(this)))
            || (*Self::value_comp(this)).call_string_ref(__v, __tree_const_iterator_6732::op_deref(&raw const __hint))
        {
            // __v < *__hint
            let mut prior = __hint;
            if op_eq___tree_const_iterator_6732_ref(prior, __tree_const_iterator_6732::new(Self::begin(this))) || {
                let this_1 = Self::value_comp(this) as *const __map_value_compare_string_f113;
                let a_2 = __tree_const_iterator_6732::op_deref(__tree_const_iterator_6732::op_dec(&raw mut prior));
                (*this_1).call(a_2, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr_).__left_.is_null() {
                    return pair_552f::new_3fdd(__hint.__ptr_, &raw mut (*__hint.__ptr_).__left_);
                }
                return pair_552f::new_3fdd(
                    prior.__ptr_,
                    &raw mut (*__static_fancy_pointer_cast_8fe1(prior.__ptr_)).base.__right_,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_string(this, __v);
        }
        if (*Self::value_comp(this)).call(__tree_const_iterator_6732::op_deref(&raw const __hint), __v) {
            // *__hint < __v
            let next = next_f5e4(__hint, 1);
            if op_eq___tree_const_iterator_6732_ref(next, __tree_const_iterator_6732::new(Self::end(this)))
                || (*Self::value_comp(this)).call_string_ref(__v, __tree_const_iterator_6732::op_deref(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator_6732::__get_np(&raw const __hint)).base.__right_.is_null() {
                    return pair_552f::new_3fdd(
                        __hint.__ptr_,
                        &raw mut (*__static_fancy_pointer_cast_8fe1(__hint.__ptr_)).base.__right_,
                    );
                }
                return pair_552f::new_3fdd(next.__ptr_, &raw mut (*next.__ptr_).__left_);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_string(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast_6bf3(__hint.__ptr_);
        pair_552f::new_3fdd(__hint.__ptr_, __dummy)
    }
}

impl __tree_e354 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_bb43 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_3cda {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_BasePage_ptr_217d {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_i32_less_i32_b11c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_isize_less_isize_allocator_isize {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_b927 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_d0de {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_0a7e {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_5374 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_ec7b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_7d21 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_adff {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_a712 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_f332 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_f6fe {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_0e98 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_e42e {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_5310 {
    pub unsafe fn __Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_dd59f(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_f027d(this)).__left_,
            *__child,
        );
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_2456 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_cd45 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_36c3 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_ea3b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_461a {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_5dee {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_c869 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_8ae9 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_eda1 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_2a69 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_b22f {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_string_0721 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_usize_less_usize_b382 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_3934 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_Tagged_Smi_480b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_8dbe {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_OpIndex_6ba4 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_Node_ptr_6ee6 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_e354 {
    pub unsafe fn __construct_node_CopyAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const CopyAssignable,
    ) -> unique_ptr_c5d8 {
        let na: *mut allocator_7a9c = Self::__node_alloc(this);
        let mut h = unique_ptr_c5d8::new_cac7(
            allocator_traits_2c66::allocate(na, 1),
            __tree_node_destructor_4bed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b71a(unique_ptr_c5d8::op_deref_aac1(&raw const h), *na, *__args);
        (*unique_ptr_c5d8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_bb43 {
    pub unsafe fn __construct_node_MoveAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const MoveAssignable,
    ) -> unique_ptr_63f3 {
        let na: *mut allocator_154b = Self::__node_alloc(this);
        let mut h = unique_ptr_63f3::new_16a0(
            allocator_traits_d9f6::allocate(na, 1),
            __tree_node_destructor_e259::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_85bc(unique_ptr_63f3::op_deref_1665(&raw const h), *na, *__args);
        (*unique_ptr_63f3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_3cda {
    pub unsafe fn __construct_node_NotAssignable_ptr_ref(
        this: *mut Self,
        __args: *const *const NotAssignable,
    ) -> unique_ptr_f47b {
        let na: *mut allocator_0d14 = Self::__node_alloc(this);
        let mut h = unique_ptr_f47b::new_56dd(
            allocator_traits_1ab6::allocate(na, 1),
            __tree_node_destructor_5c23::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_831c(unique_ptr_f47b::op_deref_7981(&raw const h), *na, *__args);
        (*unique_ptr_f47b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_BasePage_ptr_217d {
    pub unsafe fn __construct_node_BasePage_ptr_ref(this: *mut Self, __args: *const *mut BasePage) -> unique_ptr_6edf {
        let na: *mut allocator_1c61 = Self::__node_alloc(this);
        let mut h = unique_ptr_6edf::new_0ee6(
            allocator_traits_4f89::allocate(na, 1),
            __tree_node_destructor_555e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3a7a(unique_ptr_6edf::op_deref_86c2(&raw const h), *na, *__args);
        (*unique_ptr_6edf::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f64_less_f64_allocator_f64 {
    pub unsafe fn __construct_node_f64_ref(this: *mut Self, __args: *const f64) -> unique_ptr_d316 {
        let na: *mut allocator___tree_node_f64_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_d316::new_8851(
            allocator_traits_b033::allocate(na, 1),
            __tree_node_destructor_f815::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8146(unique_ptr_d316::op_deref___tree_node_f64_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_d316::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f32_less_f32_allocator_f32 {
    pub unsafe fn __construct_node_f32_ref(this: *mut Self, __args: *const f32) -> unique_ptr_3676 {
        let na: *mut allocator___tree_node_f32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_3676::new_c2d3(
            allocator_traits_087d::allocate(na, 1),
            __tree_node_destructor_4b8f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9567(unique_ptr_3676::op_deref___tree_node_f32_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_3676::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __construct_node_i32(this: *mut Self, __args: *mut i32) -> unique_ptr_8cd4 {
        let na: *mut allocator___tree_node_i32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_8cd4::new_530a(
            allocator_traits_0544::allocate(na, 1),
            __tree_node_destructor_8489::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8c61(unique_ptr_8cd4::op_deref___tree_node_i32_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_8cd4::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_i32_less_i32_b11c {
    pub unsafe fn __construct_node_i32_ref(this: *mut Self, __args: *const i32) -> unique_ptr_5aa9 {
        let na: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_5aa9::new_e501(
            allocator_traits_b004::allocate(na, 1),
            __tree_node_destructor_67a6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6b44(unique_ptr_5aa9::op_deref___tree_node_i32_void_ptr_ptr_0(&raw const h), na, *__args);
        (*unique_ptr_5aa9::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_i64_less_i64_allocator_i64 {
    pub unsafe fn __construct_node_i64_ref(this: *mut Self, __args: *const i64) -> unique_ptr_01a6 {
        let na: *mut allocator___tree_node_i64_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_01a6::new_d89e(
            allocator_traits_4237::allocate(na, 1),
            __tree_node_destructor_2150::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c3b4(unique_ptr_01a6::op_deref___tree_node_i64_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_01a6::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_isize_less_isize_allocator_isize {
    pub unsafe fn __construct_node_isize_ref(this: *mut Self, __args: *const isize) -> unique_ptr_f89a {
        let na: *mut allocator___tree_node_isize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f89a::new_0792(
            allocator_traits_21a6::allocate(na, 1),
            __tree_node_destructor_6f27::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5d4a(unique_ptr_f89a::op_deref___tree_node_isize_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_f89a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_isize(this: *mut Self, __args: *mut isize) -> unique_ptr_f89a {
        let na: *mut allocator___tree_node_isize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f89a::new_0792(
            allocator_traits_21a6::allocate(na, 1),
            __tree_node_destructor_6f27::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d731(unique_ptr_f89a::op_deref___tree_node_isize_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_f89a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn __construct_node_RuneRange_ref(this: *mut Self, __args: *const RuneRange) -> unique_ptr_34e0 {
        let na: *mut allocator___tree_node_RuneRange_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_34e0::new_bad6(
            allocator_traits_72bf::allocate(na, 1),
            __tree_node_destructor_f0c8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_67d7(unique_ptr_34e0::op_deref_b7f6(&raw const h), *na, *__args);
        (*unique_ptr_34e0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_RuneRange(this: *mut Self, __args: *mut RuneRange) -> unique_ptr_34e0 {
        let na: *mut allocator___tree_node_RuneRange_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_34e0::new_bad6(
            allocator_traits_72bf::allocate(na, 1),
            __tree_node_destructor_f0c8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e8f2(unique_ptr_34e0::op_deref_b7f6(&raw const h), *na, *__args);
        (*unique_ptr_34e0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_i16_less_i16_allocator_i16 {
    pub unsafe fn __construct_node_i16_ref(this: *mut Self, __args: *const i16) -> unique_ptr_0702 {
        let na: *mut allocator___tree_node_i16_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_0702::new_63bc(
            allocator_traits_60d7::allocate(na, 1),
            __tree_node_destructor_c7c3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8932(unique_ptr_0702::op_deref___tree_node_i16_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_0702::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_i8_less_i8_allocator_i8 {
    pub unsafe fn __construct_node_i8_ref(this: *mut Self, __args: *const i8) -> __Cr_unique_ptr_cc60_ccc60 {
        let na: *mut allocator___tree_node_i8_void_ptr = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_cc60_ccc60::new_0c73(
            allocator_traits_e333::allocate(na, 1),
            __tree_node_destructor_4aa8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_99bd(
            __Cr_unique_ptr_cc60_ccc60::op_deref___tree_node_i8_void_ptr_ptr_0(&raw const h),
            *na,
            *__args,
        );
        (*__Cr_unique_ptr_cc60_ccc60::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b4ae {
    pub unsafe fn __construct_node_i32_ref_i32_ref(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_29f4(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args, *__args_2);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_i32_ref(
        this: *mut Self,
        __args: *const pair_const_i32_i32,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9d67(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_aeb8(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_51ba(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_4a4a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut __Cr_tuple_i32_ref_2c637,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9216(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_1548(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut __Cr_tuple_i32_ref_42602,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0ede(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_i32_ref_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4dc8(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args, *__args_2);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_i32(
        this: *mut Self,
        __args: *mut pair_const_i32_i32,
    ) -> unique_ptr_cba8 {
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        let mut h = unique_ptr_cba8::new_48d5(
            allocator_traits_623f::allocate(na, 1),
            __tree_node_destructor_1c77::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7d49(unique_ptr_cba8::op_deref_6230(&raw const h), *na, *__args);
        (*unique_ptr_cba8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_6390 {
    pub unsafe fn __Cr___construct_node_i32_ref_i32_ref_i32_ref_i32_ref_2042_79e89(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const i32,
    ) -> unique_ptr_1328 {
        let na: *mut ZoneAllocator_5546 = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_10b6(
            allocator_traits_78ff::allocate(na, 1),
            __tree_node_destructor_ce4f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1ef9(unique_ptr_1328::op_deref_53ae(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_i32_ref(
        this: *mut Self,
        __args: *const pair_const_i32_i32,
    ) -> unique_ptr_1328 {
        let na: *mut ZoneAllocator_5546 = Self::__node_alloc(this);
        let mut h = unique_ptr_1328::new_10b6(
            allocator_traits_78ff::allocate(na, 1),
            __tree_node_destructor_ce4f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4d0c(unique_ptr_1328::op_deref_53ae(&raw const h), na, *__args);
        (*unique_ptr_1328::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b927 {
    pub unsafe fn __construct_node_8974(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> __Cr_unique_ptr_db01_cdb01 {
        let na: *mut allocator_d23a = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_db01_cdb01::new_d70d(
            allocator_traits_a763::allocate(na, 1),
            __tree_node_destructor_7c21::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4fe7(
            __Cr_unique_ptr_db01_cdb01::op_deref_67b1(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*__Cr_unique_ptr_db01_cdb01::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_4ee0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> __Cr_unique_ptr_db01_cdb01 {
        let na: *mut allocator_d23a = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_db01_cdb01::new_d70d(
            allocator_traits_a763::allocate(na, 1),
            __tree_node_destructor_7c21::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6e01(
            __Cr_unique_ptr_db01_cdb01::op_deref_67b1(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*__Cr_unique_ptr_db01_cdb01::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d0de {
    pub unsafe fn __Cr___construct_node_i32_ref_u32_ref_i32_ref_u32_ref_2042_941df(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const u32,
    ) -> unique_ptr_985a {
        let na: *mut ZoneAllocator_5bdf = Self::__node_alloc(this);
        let mut h = unique_ptr_985a::new_e5c1(
            allocator_traits_431e::allocate(na, 1),
            __tree_node_destructor_39a6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8444(unique_ptr_985a::op_deref_68fd(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_985a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_u32_ref(
        this: *mut Self,
        __args: *const pair_const_i32_u32,
    ) -> unique_ptr_985a {
        let na: *mut ZoneAllocator_5bdf = Self::__node_alloc(this);
        let mut h = unique_ptr_985a::new_e5c1(
            allocator_traits_431e::allocate(na, 1),
            __tree_node_destructor_39a6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1aea(unique_ptr_985a::op_deref_68fd(&raw const h), na, *__args);
        (*unique_ptr_985a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_i32_ref_u32_ref_i32_ref_u32_ref_2042_b3869(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
    ) -> unique_ptr_985a {
        let na: *mut ZoneAllocator_5bdf = Self::__node_alloc(this);
        let mut h = unique_ptr_985a::new_e5c1(
            allocator_traits_431e::allocate(na, 1),
            __tree_node_destructor_39a6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1b22(unique_ptr_985a::op_deref_68fd(&raw const h), na, *__args, *__args_2);
        (*unique_ptr_985a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_0a7e {
    pub unsafe fn __construct_node_4f64(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_cbc0 {
        let na: *mut allocator_e7c9 = Self::__node_alloc(this);
        let mut h = unique_ptr_cbc0::new_3c69(
            allocator_traits_3ac8::allocate(na, 1),
            __tree_node_destructor_9202::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8116(unique_ptr_cbc0::op_deref_ea37(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cbc0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_MoveOnlyType_i32(
        this: *mut Self,
        __args: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> unique_ptr_cbc0 {
        let na: *mut allocator_e7c9 = Self::__node_alloc(this);
        let mut h = unique_ptr_cbc0::new_3c69(
            allocator_traits_3ac8::allocate(na, 1),
            __tree_node_destructor_9202::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_060e(unique_ptr_cbc0::op_deref_ea37(&raw const h), *na, __args);
        (*unique_ptr_cbc0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5374 {
    pub unsafe fn __construct_node_22a7(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_220b {
        let na: *mut allocator_8295 = Self::__node_alloc(this);
        let mut h = unique_ptr_220b::new_7361(
            allocator_traits_289a::allocate(na, 1),
            __tree_node_destructor_befc::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_444e(unique_ptr_220b::op_deref_d3a8(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_220b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_ec7b {
    pub unsafe fn __construct_node_pair_i32_Constant(
        this: *mut Self,
        __args: *mut pair_i32_Constant,
    ) -> unique_ptr_da7d {
        let na: *mut allocator_c204 = Self::__node_alloc(this);
        let mut h = unique_ptr_da7d::new_edd8(
            allocator_traits_7139::allocate(na, 1),
            __tree_node_destructor_b4dd::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5164(unique_ptr_da7d::op_deref_785d(&raw const h), *na, __args);
        (*unique_ptr_da7d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_7d21 {
    pub unsafe fn __construct_node_1787(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_462c {
        let na: *mut allocator_0e9e = Self::__node_alloc(this);
        let mut h = unique_ptr_462c::new_9e9d(
            allocator_traits_1842::allocate(na, 1),
            __tree_node_destructor_110c::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2efe(unique_ptr_462c::op_deref_e23c(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_462c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_i32_Block_ptr(
        this: *mut Self,
        __args: *mut pair_const_i32_Block_ptr,
    ) -> unique_ptr_462c {
        let na: *mut allocator_0e9e = Self::__node_alloc(this);
        let mut h = unique_ptr_462c::new_9e9d(
            allocator_traits_1842::allocate(na, 1),
            __tree_node_destructor_110c::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6614(unique_ptr_462c::op_deref_e23c(&raw const h), *na, *__args);
        (*unique_ptr_462c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_adff {
    pub unsafe fn __construct_node_pair_string_Value(
        this: *mut Self,
        __args: *mut pair_string_Value,
    ) -> unique_ptr_a692 {
        let na: *mut allocator_856a = Self::__node_alloc(this);
        let mut h = unique_ptr_a692::new_b4da(
            allocator_traits_5ee9::allocate(na, 1),
            __tree_node_destructor_bb7a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_138e(unique_ptr_a692::op_deref_860c(&raw const h), *na, __args);
        (*unique_ptr_a692::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_dd3b {
    pub unsafe fn __construct_node_d9da(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_039c {
        let na: *mut allocator_ef50 = Self::__node_alloc(this);
        let mut h = unique_ptr_039c::new_35ac(
            allocator_traits_4d06::allocate(na, 1),
            __tree_node_destructor_82ed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1312(unique_ptr_039c::op_deref_25a1(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_pair_const_string_i32(
        this: *mut Self,
        __args: *mut pair_const_string_i32,
    ) -> unique_ptr_039c {
        let na: *mut allocator_ef50 = Self::__node_alloc(this);
        let mut h = unique_ptr_039c::new_35ac(
            allocator_traits_4d06::allocate(na, 1),
            __tree_node_destructor_82ed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6832(unique_ptr_039c::op_deref_25a1(&raw const h), *na, __args);
        (*unique_ptr_039c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_a712 {
    pub unsafe fn __construct_node_4945(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_a332 {
        let na: *mut allocator_c820 = Self::__node_alloc(this);
        let mut h = unique_ptr_a332::new_b145(
            allocator_traits_d581::allocate(na, 1),
            __tree_node_destructor_f14d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c39e(unique_ptr_a332::op_deref_78a7(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_a332::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f332 {
    pub unsafe fn __construct_node_fec1(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_4190 {
        let na: *mut allocator_176d = Self::__node_alloc(this);
        let mut h = unique_ptr_4190::new_9679(
            allocator_traits_9089::allocate(na, 1),
            __tree_node_destructor_b1c8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fabc(unique_ptr_4190::op_deref_4a25(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4190::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f6fe {
    pub unsafe fn __construct_node_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> unique_ptr_3ef1 {
        let na: *mut allocator_3e41 = Self::__node_alloc(this);
        let mut h = unique_ptr_3ef1::new_cda1(
            allocator_traits_382c::allocate(na, 1),
            __tree_node_destructor_955b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_aa4f(unique_ptr_3ef1::op_deref_baa2(&raw const h), *na, __args, __args_2);
        (*unique_ptr_3ef1::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_0e98 {
    pub unsafe fn __construct_node_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Global_Module,
    ) -> unique_ptr_983b {
        let na: *mut allocator_5891 = Self::__node_alloc(this);
        let mut h = unique_ptr_983b::new_f111(
            allocator_traits_9a8d::allocate(na, 1),
            __tree_node_destructor_e115::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_465f(unique_ptr_983b::op_deref_dcd1(&raw const h), *na, __args, __args_2);
        (*unique_ptr_983b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_e42e {
    pub unsafe fn __construct_node_3cac(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_3fa0 {
        let na: *mut allocator_f882 = Self::__node_alloc(this);
        let mut h = unique_ptr_3fa0::new_bab2(
            allocator_traits_3b62::allocate(na, 1),
            __tree_node_destructor_805d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_bb88(unique_ptr_3fa0::op_deref_b390(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_3fa0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_6094(
        this: *mut Self,
        __args: *mut pair_const_string_CapturedOperation,
    ) -> unique_ptr_3fa0 {
        let na: *mut allocator_f882 = Self::__node_alloc(this);
        let mut h = unique_ptr_3fa0::new_bab2(
            allocator_traits_3b62::allocate(na, 1),
            __tree_node_destructor_805d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_38f5(unique_ptr_3fa0::op_deref_b390(&raw const h), *na, __args);
        (*unique_ptr_3fa0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5310 {
    pub unsafe fn __construct_node_d303(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_cd7f {
        let na: *mut allocator_4e6e = Self::__Cr___node_alloc_b611f(this);
        let mut h = unique_ptr_cd7f::new_5419(
            allocator_traits_04c6::__Cr_allocate_allocator_4e6e_ref_usize_53198(na, 1),
            __tree_node_destructor_3916::__Cr_new_allocator_4e6e_ref_bool_516d8(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0a61(unique_ptr_cd7f::op_deref_8e23(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_cd7f::__Cr_get_deleter_887a4(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_2456 {
    pub unsafe fn __construct_node_pair_string_CanonicalTypeIndex(
        this: *mut Self,
        __args: *mut pair_string_CanonicalTypeIndex,
    ) -> unique_ptr_5028 {
        let na: *mut allocator_36cd = Self::__node_alloc(this);
        let mut h = unique_ptr_5028::new_a53f(
            allocator_traits_20f0::allocate(na, 1),
            __tree_node_destructor_6e4f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b95d(unique_ptr_5028::op_deref_7aef(&raw const h), *na, __args);
        (*unique_ptr_5028::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f4a3 {
    pub unsafe fn __construct_node_pair_const_u32_i32_ref(
        this: *mut Self,
        __args: *const pair_const_u32_i32,
    ) -> unique_ptr_a777 {
        let na: *mut allocator_6c41 = Self::__node_alloc(this);
        let mut h = unique_ptr_a777::new_bbab(
            allocator_traits_8989::allocate(na, 1),
            __tree_node_destructor_ae8b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4a4c(unique_ptr_a777::op_deref_0fd6(&raw const h), *na, *__args);
        (*unique_ptr_a777::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_dc5d {
    pub unsafe fn __construct_node_074b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_3: *mut tuple,
    ) -> unique_ptr_7f6c {
        let na: *mut allocator_0769 = Self::__node_alloc(this);
        let mut h = unique_ptr_7f6c::new_f480(
            allocator_traits_d942::allocate(na, 1),
            __tree_node_destructor_da23::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_20cb(unique_ptr_7f6c::op_deref_5b8a(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_7f6c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_cd45 {
    pub unsafe fn __construct_node_55b0(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_usize_ref,
        __args_3: *mut tuple,
    ) -> __Cr_unique_ptr_6153_26153 {
        let na: *mut allocator_8435 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_6153_26153::new_5333(
            allocator_traits_7925::allocate(na, 1),
            __tree_node_destructor_75f7::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2a0a(
            __Cr_unique_ptr_6153_26153::op_deref_d904(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*__Cr_unique_ptr_6153_26153::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_cd20(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_70780,
        __args_3: *mut tuple,
    ) -> __Cr_unique_ptr_6153_26153 {
        let na: *mut allocator_8435 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_6153_26153::new_5333(
            allocator_traits_7925::allocate(na, 1),
            __tree_node_destructor_75f7::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2307(
            __Cr_unique_ptr_6153_26153::op_deref_d904(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*__Cr_unique_ptr_6153_26153::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_36c3 {
    pub unsafe fn __construct_node_9622(
        this: *mut Self,
        __args: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> unique_ptr_cbb3 {
        let na: *mut allocator_94d0 = Self::__node_alloc(this);
        let mut h = unique_ptr_cbb3::new_c76a(
            allocator_traits_55f2::allocate(na, 1),
            __tree_node_destructor_9481::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8727(unique_ptr_cbb3::op_deref_f162(&raw const h), *na, __args);
        (*unique_ptr_cbb3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType_usize,
    ) -> unique_ptr_cbb3 {
        let na: *mut allocator_94d0 = Self::__node_alloc(this);
        let mut h = unique_ptr_cbb3::new_c76a(
            allocator_traits_55f2::allocate(na, 1),
            __tree_node_destructor_9481::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e6b8(unique_ptr_cbb3::op_deref_f162(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_cbb3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_ea3b {
    pub unsafe fn __construct_node_pair_const_CrashKeyId_string(
        this: *mut Self,
        __args: *mut pair_const_CrashKeyId_string,
    ) -> unique_ptr_d9ef {
        let na: *mut allocator_88eb = Self::__node_alloc(this);
        let mut h = unique_ptr_d9ef::new_2127(
            allocator_traits_9b20::allocate(na, 1),
            __tree_node_destructor_97c6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_08b4(unique_ptr_d9ef::op_deref_b890(&raw const h), *na, __args);
        (*unique_ptr_d9ef::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_461a {
    pub unsafe fn __construct_node_c1d1(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_UseCounterFeature_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_7aab {
        let na: *mut allocator_2c6d = Self::__node_alloc(this);
        let mut h = unique_ptr_7aab::new_676d(
            allocator_traits_2ebf::allocate(na, 1),
            __tree_node_destructor_af5b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_83c5(unique_ptr_7aab::op_deref_d3c8(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_7aab::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5dee {
    pub unsafe fn __construct_node_bf13(
        this: *mut Self,
        __args: *const pair_const_MachineRepresentation_i32,
    ) -> unique_ptr_d67b {
        let na: *mut allocator_ef4a = Self::__node_alloc(this);
        let mut h = unique_ptr_d67b::new_788e(
            allocator_traits_43be::allocate(na, 1),
            __tree_node_destructor_c91b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fd21(unique_ptr_d67b::op_deref_2029(&raw const h), *na, *__args);
        (*unique_ptr_d67b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_MachineRepresentation_i32_ref(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> unique_ptr_d67b {
        let na: *mut allocator_ef4a = Self::__node_alloc(this);
        let mut h = unique_ptr_d67b::new_788e(
            allocator_traits_43be::allocate(na, 1),
            __tree_node_destructor_c91b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a186(unique_ptr_d67b::op_deref_2029(&raw const h), *na, *__args, *__args_2);
        (*unique_ptr_d67b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_c869 {
    pub unsafe fn __construct_node_da1c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_MachineRepresentation_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_6c22 {
        let na: *mut allocator_87bb = Self::__node_alloc(this);
        let mut h = unique_ptr_6c22::new_6a54(
            allocator_traits_1b3c::allocate(na, 1),
            __tree_node_destructor_0993::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9246(unique_ptr_6c22::op_deref_1f10(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_6c22::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_b499(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_AllocatedOperand,
    ) -> unique_ptr_6c22 {
        let na: *mut allocator_87bb = Self::__node_alloc(this);
        let mut h = unique_ptr_6c22::new_6a54(
            allocator_traits_1b3c::allocate(na, 1),
            __tree_node_destructor_0993::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_03ac(unique_ptr_6c22::op_deref_1f10(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_6c22::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_8ae9 {
    pub unsafe fn __construct_node_b112(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_MachineRepresentation_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_c849 {
        let na: *mut allocator_6e99 = Self::__node_alloc(this);
        let mut h = unique_ptr_c849::new_1c05(
            allocator_traits_f050::allocate(na, 1),
            __tree_node_destructor_3aa6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_686d(unique_ptr_c849::op_deref_48d8(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_c849::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_15d8(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut vector_ConstantOperand,
    ) -> unique_ptr_c849 {
        let na: *mut allocator_6e99 = Self::__node_alloc(this);
        let mut h = unique_ptr_c849::new_1c05(
            allocator_traits_f050::allocate(na, 1),
            __tree_node_destructor_3aa6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d2f8(unique_ptr_c849::op_deref_48d8(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_c849::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_eda1 {
    pub unsafe fn __construct_node_7013(this: *mut Self, __args: *mut pair_998d) -> unique_ptr_16b0 {
        let na: *mut allocator_910e = Self::__node_alloc(this);
        let mut h = unique_ptr_16b0::new_710d(
            allocator_traits_69af::allocate(na, 1),
            __tree_node_destructor_0c3d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5990(unique_ptr_16b0::op_deref_d650(&raw const h), *na, *__args);
        (*unique_ptr_16b0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_2a69 {
    pub unsafe fn __construct_node_pair_const_Key_Key_ref(
        this: *mut Self,
        __args: *const pair_const_Key_Key,
    ) -> unique_ptr_d00f {
        let na: *mut allocator_0e19 = Self::__node_alloc(this);
        let mut h = unique_ptr_d00f::new_d44d(
            allocator_traits_4776::allocate(na, 1),
            __tree_node_destructor_7f88::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0604(unique_ptr_d00f::op_deref_34aa(&raw const h), *na, __args);
        (*unique_ptr_d00f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_752b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_Key_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_d00f {
        let na: *mut allocator_0e19 = Self::__node_alloc(this);
        let mut h = unique_ptr_d00f::new_d44d(
            allocator_traits_4776::allocate(na, 1),
            __tree_node_destructor_7f88::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_bb4d(unique_ptr_d00f::op_deref_34aa(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_d00f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b22f {
    pub unsafe fn __construct_node_58be(this: *mut Self, __args: *const pair_const_ShuffleKey_6bb4) -> unique_ptr_0361 {
        let na: *mut allocator_e324 = Self::__node_alloc(this);
        let mut h = unique_ptr_0361::new_9df2(
            allocator_traits_e4ce::allocate(na, 1),
            __tree_node_destructor_7cf6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6a60(unique_ptr_0361::op_deref_ef9e(&raw const h), *na, __args);
        (*unique_ptr_0361::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_1d50(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_ShuffleKey_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_0361 {
        let na: *mut allocator_e324 = Self::__node_alloc(this);
        let mut h = unique_ptr_0361::new_9df2(
            allocator_traits_e4ce::allocate(na, 1),
            __tree_node_destructor_7cf6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9ef4(unique_ptr_0361::op_deref_ef9e(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_0361::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_string_0721 {
    pub unsafe fn __construct_node_string_ref(this: *mut Self, __args: *const string) -> unique_ptr_23fa {
        let na: *mut allocator___tree_node_string_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_23fa::new_6912(
            allocator_traits_5304::__Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_b81eb(na, 1),
            __tree_node_destructor_ed72::__Cr_new_allocator___tree_node_string_void_ptr_ref_bool_9c65c(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c7ec(unique_ptr_23fa::op_deref_56e7(&raw const h), *na, __args);
        (*unique_ptr_23fa::__Cr_get_deleter_4f946(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_string(this: *mut Self, __args: *mut string) -> unique_ptr_23fa {
        let na: *mut allocator___tree_node_string_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_23fa::new_6912(
            allocator_traits_5304::__Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_b81eb(na, 1),
            __tree_node_destructor_ed72::__Cr_new_allocator___tree_node_string_void_ptr_ref_bool_9c65c(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8fdd(unique_ptr_23fa::op_deref_56e7(&raw const h), *na, __args);
        (*unique_ptr_23fa::__Cr_get_deleter_4f946(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_u8_less_u8_allocator_u8 {
    pub unsafe fn __construct_node_u8_ref(this: *mut Self, __args: *const u8) -> unique_ptr_9a34 {
        let na: *mut allocator___tree_node_u8_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_9a34::new_90a8(
            allocator_traits_2da6::allocate(na, 1),
            __tree_node_destructor_ec89::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_23ad(unique_ptr_9a34::op_deref___tree_node_u8_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_9a34::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    pub unsafe fn __construct_node_u32(this: *mut Self, __args: *mut u32) -> unique_ptr_7285 {
        let na: *mut allocator___tree_node_u32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_7285::new_1bae(
            allocator_traits_f64e::allocate(na, 1),
            __tree_node_destructor_7eb3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a824(unique_ptr_7285::op_deref___tree_node_u32_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_7285::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_u64_less_u64_allocator_u64 {
    pub unsafe fn __construct_node_u64_ref(this: *mut Self, __args: *const u64) -> unique_ptr_ec4c {
        let na: *mut allocator___tree_node_u64_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_ec4c::new_cd03(
            allocator_traits_41ab::allocate(na, 1),
            __tree_node_destructor_8b2e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_531a(unique_ptr_ec4c::op_deref___tree_node_u64_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_ec4c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn __construct_node_usize(this: *mut Self, __args: *mut usize) -> unique_ptr_242f {
        let na: *mut allocator___tree_node_usize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_242f::new_03e1(
            allocator_traits_7d7f::allocate(na, 1),
            __tree_node_destructor_3145::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b739(unique_ptr_242f::op_deref___tree_node_usize_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_242f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_usize_less_usize_b382 {
    pub unsafe fn __construct_node_usize(this: *mut Self, __args: *mut usize) -> unique_ptr_f048 {
        let na: *mut StrongRootAllocator___tree_node_usize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f048::new_ab70(
            allocator_traits_eeed::allocate(na, 1),
            __tree_node_destructor_bb69::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4a00(unique_ptr_f048::op_deref___tree_node_usize_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_f048::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_u16_less_u16_allocator_u16 {
    pub unsafe fn __construct_node_u16_ref(this: *mut Self, __args: *const u16) -> __Cr_unique_ptr_03ba_603ba {
        let na: *mut allocator___tree_node_u16_void_ptr = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_03ba_603ba::new_96c0(
            allocator_traits_87e7::allocate(na, 1),
            __tree_node_destructor_60fd::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_163c(
            __Cr_unique_ptr_03ba_603ba::op_deref___tree_node_u16_void_ptr_ptr_0(&raw const h),
            *na,
            *__args,
        );
        (*__Cr_unique_ptr_03ba_603ba::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_NormalPage_ptr_d5d9 {
    pub unsafe fn __construct_node_NormalPage_ptr(this: *mut Self, __args: *mut *mut NormalPage) -> unique_ptr_f771 {
        let na: *mut allocator_b59d = Self::__node_alloc(this);
        let mut h = unique_ptr_f771::new_9302(
            allocator_traits_f046::allocate(na, 1),
            __tree_node_destructor_bd0e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ab80(unique_ptr_f771::op_deref_b369(&raw const h), *na, *__args);
        (*unique_ptr_f771::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_3934 {
    pub unsafe fn __construct_node_PositionTableEntry_ref(
        this: *mut Self,
        __args: *const PositionTableEntry,
    ) -> unique_ptr_f2a4 {
        let na: *mut allocator_b7cd = Self::__node_alloc(this);
        let mut h = unique_ptr_f2a4::new_ac01(
            allocator_traits_0a22::allocate(na, 1),
            __tree_node_destructor_b2ca::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8ce5(unique_ptr_f2a4::op_deref_8e9c(&raw const h), *na, *__args);
        (*unique_ptr_f2a4::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Tagged_Smi_480b {
    pub unsafe fn __construct_node_Tagged_Smi(this: *mut Self, __args: *mut Tagged_Smi) -> unique_ptr_cde2 {
        let na: *mut allocator___tree_node_Tagged_Smi_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_cde2::new_2bab(
            allocator_traits_4bd9::allocate(na, 1),
            __tree_node_destructor_de5e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1e3a(unique_ptr_cde2::op_deref_458d(&raw const h), *na, *__args);
        (*unique_ptr_cde2::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_8dbe {
    pub unsafe fn __construct_node_InstructionOperand_ref(
        this: *mut Self,
        __args: *const InstructionOperand,
    ) -> unique_ptr_42a6 {
        let na: *mut allocator_570f = Self::__node_alloc(this);
        let mut h = unique_ptr_42a6::new_53db(
            allocator_traits_25f8::allocate(na, 1),
            __tree_node_destructor_acfc::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1d77(unique_ptr_42a6::op_deref_7514(&raw const h), *na, *__args);
        (*unique_ptr_42a6::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __construct_node_Node_ptr(
        this: *mut Self,
        __args: *mut *mut crate::src::compiler::node::Node,
    ) -> unique_ptr_ebe8 {
        let na: *mut allocator___tree_node_Node_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_ebe8::new_c273(
            allocator_traits_2277::allocate(na, 1),
            __tree_node_destructor_b092::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0856(unique_ptr_ebe8::op_deref_724f(&raw const h), *na, *__args);
        (*unique_ptr_ebe8::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_OpIndex_6ba4 {
    pub unsafe fn __construct_node_OpIndex_ref(this: *mut Self, __args: *const OpIndex) -> unique_ptr_f80f {
        let na: *mut allocator___tree_node_OpIndex_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_f80f::new_6f62(
            allocator_traits_d12e::allocate(na, 1),
            __tree_node_destructor_86c0::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d69c(unique_ptr_f80f::op_deref_e3a5(&raw const h), *na, *__args);
        (*unique_ptr_f80f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Node_ptr_6ee6 {
    pub unsafe fn __construct_node_Node_ptr_ref(this: *mut Self, __args: *const *mut Node) -> unique_ptr_eef6 {
        let na: *mut crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_eef6::new_8266(
            allocator_traits_dd06::allocate(na, 1),
            __tree_node_destructor_e1e8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9e9c(unique_ptr_eef6::op_deref_a718(&raw const h), *na, *__args);
        (*unique_ptr_eef6::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_void_ptr_60f7 {
    pub unsafe fn __construct_node_void_ptr(this: *mut Self, __args: *mut *mut rt::c_void) -> unique_ptr_8cde {
        let na: *mut allocator___tree_node_void_ptr_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_8cde::new_11f0(
            allocator_traits_d040::allocate(na, 1),
            __tree_node_destructor_d081::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_dd06(unique_ptr_8cde::op_deref_46d8(&raw const h), *na, *__args);
        (*unique_ptr_8cde::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_ea3b {
    pub unsafe fn __emplace_multi_pair_const_CrashKeyId_string(
        this: *mut Self,
        __args: *mut pair_const_CrashKeyId_string,
    ) -> __tree_iterator_7f32 {
        let mut h = Self::__construct_node_pair_const_CrashKeyId_string(this, __args);
        let ___h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child: *mut *mut __tree_node_base_void_ptr = Self::__find_leaf_high(
            this,
            &raw mut parent,
            __tree_node_b088::__get_value(unique_ptr_d9ef::op_arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast_51bb(unique_ptr_d9ef::get(&raw const h)),
        );
        __tree_iterator_7f32::new(__static_fancy_pointer_cast_606d(unique_ptr_d9ef::release(&raw mut h)))
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __emplace_multi_Node_ptr(
        this: *mut Self,
        __args: *mut *mut crate::src::compiler::node::Node,
    ) -> __tree_iterator_Node_ptr_1473 {
        let mut h = Self::__construct_node_Node_ptr(this, __args);
        let ___h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child: *mut *mut __tree_node_base_void_ptr = Self::__find_leaf_high(
            this,
            &raw mut parent,
            crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(unique_ptr_ebe8::op_arrow(
                &raw const h,
            )),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast_a8da(unique_ptr_ebe8::get(&raw const h)),
        );
        __tree_iterator_Node_ptr_1473::new(__static_fancy_pointer_cast_6a17(unique_ptr_ebe8::release(&raw mut h)))
    }

    pub unsafe fn __emplace_multi_Node_ptr_ref(
        this: *mut Self,
        __args: *const *mut crate::src::compiler::node::Node,
    ) -> __tree_iterator_Node_ptr_1473 {
        let mut h = Self::__construct_node_Node_ptr_ref(this, __args);
        let ___h = rt::guard(&raw mut h);
        let mut parent = std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>();
        let child: *mut *mut __tree_node_base_void_ptr = Self::__find_leaf_high(
            this,
            &raw mut parent,
            crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(unique_ptr_ebe8::op_arrow(
                &raw const h,
            )),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast_a8da(unique_ptr_ebe8::get(&raw const h)),
        );
        __tree_iterator_Node_ptr_1473::new(__static_fancy_pointer_cast_6a17(unique_ptr_ebe8::release(&raw mut h)))
    }
}

impl __tree_e354 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_e37d) -> __tree_iterator_c95c {
        let mut r = __tree_iterator_c95c::new(__ptr);
        __tree_iterator_c95c::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_9ed6(__ptr),
        );
        r
    }
}

impl __tree_bb43 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_2327) -> __tree_iterator_669c {
        let mut r = __tree_iterator_669c::new(__ptr);
        __tree_iterator_669c::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_b91f(__ptr),
        );
        r
    }
}

impl __tree_3cda {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
    ) -> __tree_iterator_fc4b {
        let mut r = __tree_iterator_fc4b::new(__ptr);
        __tree_iterator_fc4b::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_2a18(__ptr),
        );
        r
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_RuneRange_void_ptr,
    ) -> __tree_iterator_RuneRange_33a8 {
        let mut r = __tree_iterator_RuneRange_33a8::new(__ptr);
        __tree_iterator_RuneRange_33a8::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_a299(__ptr),
        );
        r
    }
}

impl __tree_b4ae {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> __tree_iterator_730f {
        let mut r = __tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(__ptr);
        __tree_iterator_730f::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(__ptr),
        );
        r
    }
}

impl __tree_6390 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node___value_type_i32_i32_void_ptr,
    ) -> __tree_iterator_730f {
        let mut r = __tree_iterator_730f::new___tree_node___value_type_i32_i32_void_ptr_ptr(__ptr);
        __tree_iterator_730f::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_4d73___tree_node___value_type_i32_i32_void_ptr_ptr_ref(__ptr),
        );
        r
    }
}

impl __tree_d0de {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> __tree_iterator_8063 {
        let mut r = __tree_iterator_8063::new(__ptr);
        __tree_iterator_8063::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_e28d(__ptr),
        );
        r
    }
}

impl __tree_0a7e {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_d46e) -> __tree_iterator_5447 {
        let mut r = __tree_iterator_5447::new___tree_node_d46e_ptr(__ptr);
        __tree_iterator_5447::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_99a3(__ptr),
        );
        r
    }
}

impl __tree_5374 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_24d6) -> __tree_iterator_94fa {
        let mut r = __tree_iterator_94fa::new(__ptr);
        __tree_iterator_94fa::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_175c(__ptr),
        );
        r
    }
}

impl __tree_2a69 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node___value_type_Key_Key_void_ptr,
    ) -> __tree_iterator_42c5 {
        let mut r = __tree_iterator_42c5::new(__ptr);
        __tree_iterator_42c5::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_ce3b(__ptr),
        );
        r
    }
}

impl __tree_string_0721 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_string_void_ptr,
    ) -> __tree_iterator_string_d3f1 {
        let mut r = __tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_ef7f4(__ptr);
        __tree_iterator_string_d3f1::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_6ef7(__ptr),
        );
        r
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_usize_void_ptr,
    ) -> __tree_iterator_usize_c8e3 {
        let mut r = __tree_iterator_usize_c8e3::new(__ptr);
        __tree_iterator_usize_c8e3::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_9485(__ptr),
        );
        r
    }
}

impl __tree_e354 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_9ef8) -> __tree_iterator_c95c {
        let np = __tree_const_iterator_9ef8::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_7a9c = Self::__node_alloc(this);
        allocator_traits_2c66::deallocate(na, np, 1);
        r
    }
}

impl __tree_bb43 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_e4f5) -> __tree_iterator_669c {
        let np = __tree_const_iterator_e4f5::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_154b = Self::__node_alloc(this);
        allocator_traits_d9f6::deallocate(na, np, 1);
        r
    }
}

impl __tree_3cda {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_62c7) -> __tree_iterator_fc4b {
        let np = __tree_const_iterator_62c7::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_0d14 = Self::__node_alloc(this);
        allocator_traits_1ab6::deallocate(na, np, 1);
        r
    }
}

impl __tree_RuneRange_8d85 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_RuneRange_47c9) -> __tree_iterator_RuneRange_33a8 {
        let np = __tree_const_iterator_RuneRange_47c9::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator___tree_node_RuneRange_void_ptr = Self::__node_alloc(this);
        allocator_traits_72bf::deallocate(na, np, 1);
        r
    }
}

impl __tree_b4ae {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_5da7) -> __tree_iterator_730f {
        let np = __tree_const_iterator_5da7::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_dba3 = Self::__node_alloc(this);
        allocator_traits_623f::deallocate(na, np, 1);
        r
    }
}

impl __tree_6390 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_5da7) -> __tree_iterator_730f {
        let np = __tree_const_iterator_5da7::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut ZoneAllocator_5546 = Self::__node_alloc(this);
        r
    }
}

impl __tree_d0de {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_c4c2) -> __tree_iterator_8063 {
        let np = __tree_const_iterator_c4c2::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut ZoneAllocator_5bdf = Self::__node_alloc(this);
        r
    }
}

impl __tree_0a7e {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_f7b5) -> __tree_iterator_5447 {
        let np = __tree_const_iterator_f7b5::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_e7c9 = Self::__node_alloc(this);
        allocator_traits_3ac8::deallocate(na, np, 1);
        r
    }
}

impl __tree_5374 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_b51b) -> __tree_iterator_94fa {
        let np = __tree_const_iterator_b51b::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_8295 = Self::__node_alloc(this);
        allocator_traits_289a::deallocate(na, np, 1);
        r
    }
}

impl __tree_2a69 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_17de) -> __tree_iterator_42c5 {
        let np = __tree_const_iterator_17de::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_0e19 = Self::__node_alloc(this);
        allocator_traits_4776::deallocate(na, np, 1);
        r
    }
}

impl __tree_string_0721 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_string_3d7e) -> __tree_iterator_string_d3f1 {
        let np = __tree_const_iterator_string_3d7e::__Cr___get_np_const_66078(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator___tree_node_string_void_ptr = Self::__node_alloc(this);
        allocator_traits_5304::__Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_c7aba(
            *na,
            __tree_const_iterator_string_3d7e::__Cr_op_deref_const_c6700(&raw const __p) as *mut string,
        );
        allocator_traits_5304::__Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_068bd(na, np, 1);
        r
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_usize_1501) -> __tree_iterator_usize_c8e3 {
        let np = __tree_const_iterator_usize_1501::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator___tree_node_usize_void_ptr = Self::__node_alloc(this);
        allocator_traits_7d7f::deallocate(na, np, 1);
        r
    }
}

impl __tree_e354 {
    pub unsafe fn __erase_unique_const_CopyAssignable_ptr(this: *mut Self, __k: *const *const CopyAssignable) -> usize {
        let i = Self::find_const_CopyAssignable_ptr(this, __k);
        if op_eq___tree_iterator_c95c_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_9ef8::new(i));
        1
    }
}

impl __tree_bb43 {
    pub unsafe fn __erase_unique_const_MoveAssignable_ptr(this: *mut Self, __k: *const *const MoveAssignable) -> usize {
        let i = Self::find_const_MoveAssignable_ptr(this, __k);
        if op_eq___tree_iterator_669c_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_e4f5::new(i));
        1
    }
}

impl __tree_3cda {
    pub unsafe fn __erase_unique_const_NotAssignable_ptr(this: *mut Self, __k: *const *const NotAssignable) -> usize {
        let i = Self::find_const_NotAssignable_ptr(this, __k);
        if op_eq___tree_iterator_fc4b_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_62c7::new(i));
        1
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if op_eq___tree_iterator_i32_4dcd_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_i32_50d3::new(i));
        1
    }
}

impl __tree_b4ae {
    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if op_eq___tree_iterator_730f_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_5da7::new___tree_iterator_730f(i));
        1
    }
}

impl __tree_6390 {
    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if op_eq___tree_iterator_730f_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_5da7::new___tree_iterator_730f(i));
        1
    }
}

impl __tree_d0de {
    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if op_eq___tree_iterator_8063_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_c4c2::new___tree_iterator_8063(i));
        1
    }
}

impl __tree_2a69 {
    pub unsafe fn __erase_unique_Key(this: *mut Self, __k: *const InterpreterState_Key) -> usize {
        let i = Self::find_Key(this, __k);
        if op_eq___tree_iterator_42c5_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_17de::new(i));
        1
    }
}

impl __tree_usize_less_usize_allocator_usize {
    pub unsafe fn __erase_unique_usize(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_usize(this, __k);
        if op_eq___tree_iterator_usize_c8e3_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_usize_1501::new(i));
        1
    }
}

impl __tree_6cd1 {
    pub unsafe fn __count_unique_HeapObjectHeader_ptr(this: *const Self, __k: *const *mut HeapObjectHeader) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_746d::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_746d::call(
                &raw const comp,
                __k,
                __tree_node_HeapObjectHeader_ptr_void_ptr::__get_value(rt_),
            );
            if __lazy_compare_result_ea45::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_3c5f((*rt_).base.base.__left_);
            } else if __lazy_compare_result_ea45::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_3c5f((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_i32_less_i32_allocator_i32 {
    pub unsafe fn __count_unique_i32(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_less_i32_i32_i32::new(*Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_less_i32_i32_i32::call(
                *__k,
                *__tree_node_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __static_fancy_pointer_cast_f4e0((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __static_fancy_pointer_cast_f4e0((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_b4ae {
    pub unsafe fn __count_unique_i32(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_8186::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_8186::call(
                &raw const comp,
                *__k,
                *__tree_node___value_type_i32_i32_void_ptr::__get_value(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __static_fancy_pointer_cast_26c9((*rt_).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __static_fancy_pointer_cast_26c9((*rt_).__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_5310 {
    pub unsafe fn __count_unique_string(this: *const Self, __k: *const string) -> usize {
        let mut rt_ = Self::__Cr___root_const_33394(this);
        let comp = __lazy_synth_three_way_comparator_6095::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator_6095::call(
                &raw const comp,
                __k,
                __tree_node_c7d7::__Cr___get_value_bec2b(rt_),
            );
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __static_fancy_pointer_cast_7543((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __static_fancy_pointer_cast_7543((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_Node_ptr_6ee6 {
    pub unsafe fn __count_unique_Node_ptr(this: *const Self, __k: *const *mut Node) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f::new(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f::call(
                &raw const comp,
                __k,
                __tree_node_Node_ptr_void_ptr::__get_value(rt_),
            );
            if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_a003((*rt_).base.base.__left_);
            } else if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_a003((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_b5e7 {
    pub unsafe fn __count_multi_const_AstRawString_ptr(this: *const Self, __k: *const *const AstRawString) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_79e4::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_79e4::call(&raw const comp, __k, __tree_node_a337::__get_value(rt_));
            if __lazy_compare_result_0f8b::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_ed88(rt_);
                rt_ = __static_fancy_pointer_cast_7c04((*rt_).base.base.__left_);
            } else if __lazy_compare_result_0f8b::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_7c04((*rt_).base.__right_);
            } else {
                return distance_0753(
                    Self::__lower_bound_multi_const_AstRawString_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_7c04((*rt_).base.base.__left_),
                        __static_fancy_pointer_cast_ed88(rt_),
                    ),
                    Self::__upper_bound_multi_const_AstRawString_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_7c04((*rt_).base.__right_),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __count_multi_Node_ptr(
        this: *const Self,
        __k: *const *mut crate::src::compiler::node::Node,
    ) -> usize {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root(this);
        let comp = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d::new(
            Self::value_comp_const(this),
        );
        while !rt_.is_null() {
            let comp_res = __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d::call(
                &raw const comp,
                __k,
                crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(rt_),
            );
            if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_0550(rt_);
                rt_ = __static_fancy_pointer_cast_05ac((*rt_).base.base.__left_);
            } else if __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_05ac((*rt_).base.__right_);
            } else {
                return distance_b74a(
                    Self::__lower_bound_multi_Node_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_05ac((*rt_).base.base.__left_),
                        __static_fancy_pointer_cast_0550(rt_),
                    ),
                    Self::__upper_bound_multi_Node_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_05ac((*rt_).base.__right_),
                        result,
                    ),
                ) as usize;
            }
        }
        0
    }
}

impl __tree_b5e7 {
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
                __result = __static_fancy_pointer_cast_ed88(__root);
                __root = __static_fancy_pointer_cast_7c04((*__root).base.base.__left_);
            } else {
                __root = __static_fancy_pointer_cast_7c04((*__root).base.__right_);
            }
        }
        __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __lower_bound_multi_Node_ptr(
        this: *const Self,
        __v: *const *mut crate::src::compiler::node::Node,
        mut __root: *mut crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        while !__root.is_null() {
            if !(*Self::value_comp_const(this))
                .call(*crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(__root), *__v)
            {
                __result = __static_fancy_pointer_cast_0550(__root);
                __root = __static_fancy_pointer_cast_05ac((*__root).base.base.__left_);
            } else {
                __root = __static_fancy_pointer_cast_05ac((*__root).base.__right_);
            }
        }
        __tree_const_iterator_Node_ptr_cf3d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }
}

impl __tree_b5e7 {
    pub unsafe fn __upper_bound_multi_const_AstRawString_ptr(
        this: *const Self,
        __v: *const *const AstRawString,
        mut __root: *mut __tree_node_a337,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_ff28 {
        while !__root.is_null() {
            if __map_value_compare_c6e9::call(
                Self::value_comp_const(this),
                *__v,
                *__tree_node_a337::__get_value(__root),
            ) {
                __result = __static_fancy_pointer_cast_ed88(__root);
                __root = __static_fancy_pointer_cast_7c04((*__root).base.base.__left_);
            } else {
                __root = __static_fancy_pointer_cast_7c04((*__root).base.__right_);
            }
        }
        __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }
}

impl __tree_Node_ptr_7bf9 {
    pub unsafe fn __upper_bound_multi_Node_ptr(
        this: *const Self,
        __v: *const *mut crate::src::compiler::node::Node,
        mut __root: *mut crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr,
        mut __result: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> __tree_const_iterator_Node_ptr_cf3d {
        while !__root.is_null() {
            if (*Self::value_comp_const(this))
                .call(*__v, *crate::src::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::__get_value(__root))
            {
                __result = __static_fancy_pointer_cast_0550(__root);
                __root = __static_fancy_pointer_cast_05ac((*__root).base.base.__left_);
            } else {
                __root = __static_fancy_pointer_cast_05ac((*__root).base.__right_);
            }
        }
        __tree_const_iterator_Node_ptr_cf3d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(__result)
    }
}

impl __tree_b5e7 {
    pub unsafe fn __equal_range_multi_const_AstRawString_ptr(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> pair_2ca4 {
        let mut result = Self::__end_node_const(this);
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_79e4::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_79e4::call(&raw const comp, __k, __tree_node_a337::__get_value(rt_));
            if __lazy_compare_result_0f8b::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_ed88(rt_);
                rt_ = __static_fancy_pointer_cast_7c04((*rt_).base.base.__left_);
            } else if __lazy_compare_result_0f8b::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_7c04((*rt_).base.__right_);
            } else {
                return pair_2ca4::new_d459(
                    Self::__lower_bound_multi_const_AstRawString_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_7c04((*rt_).base.base.__left_),
                        __static_fancy_pointer_cast_ed88(rt_),
                    ),
                    Self::__upper_bound_multi_const_AstRawString_ptr(
                        this,
                        __k,
                        __static_fancy_pointer_cast_7c04((*rt_).base.__right_),
                        result,
                    ),
                );
            }
        }
        pair_2ca4::new_d459(
            __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
            __tree_const_iterator_ff28::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(result),
        )
    }
}
