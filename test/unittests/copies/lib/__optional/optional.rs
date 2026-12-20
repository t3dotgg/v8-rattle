//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__functional::function::__Cr_function_703b7;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::construct_at::__construct_at_string_ptr_i8_array_ref_43;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_assign_base_bbc01,
    __Cr___optional_copy_assign_base_function_fn_0_14fa7, __Cr___optional_copy_assign_base_function_fn_0_15918,
    __Cr___optional_copy_assign_base_function_fn_0_16899, __Cr___optional_copy_assign_base_function_fn_0_3f3b3,
    __Cr___optional_copy_assign_base_function_fn_0_434d5, __Cr___optional_copy_assign_base_function_fn_0_4d34e,
    __Cr___optional_copy_assign_base_function_fn_0_73c8a, __Cr___optional_copy_assign_base_function_fn_0_7faa4,
    __Cr___optional_copy_assign_base_function_fn_0_8c910, __Cr___optional_copy_assign_base_function_fn_0_91c0d,
    __Cr___optional_copy_assign_base_function_fn_0_91ed4, __Cr___optional_copy_assign_base_function_fn_0_9535a,
    __Cr___optional_copy_assign_base_function_fn_0_aa552, __Cr___optional_copy_assign_base_function_fn_0_ae08d,
    __Cr___optional_copy_assign_base_function_fn_0_aeb3a, __Cr___optional_copy_assign_base_function_fn_0_c8f16,
    __Cr___optional_copy_assign_base_function_fn_0_dc125, __Cr___optional_copy_base_def05,
    __Cr___optional_copy_base_function_fn_0_158eb, __Cr___optional_copy_base_function_fn_0_25bed,
    __Cr___optional_copy_base_function_fn_0_2f09f, __Cr___optional_copy_base_function_fn_0_333c5,
    __Cr___optional_copy_base_function_fn_0_4626c, __Cr___optional_copy_base_function_fn_0_4c10d,
    __Cr___optional_copy_base_function_fn_0_6a44d, __Cr___optional_copy_base_function_fn_0_929c3,
    __Cr___optional_copy_base_function_fn_0_930d2, __Cr___optional_copy_base_function_fn_0_93c9a,
    __Cr___optional_copy_base_function_fn_0_9475f, __Cr___optional_copy_base_function_fn_0_98950,
    __Cr___optional_copy_base_function_fn_0_bc7b8, __Cr___optional_copy_base_function_fn_0_c2227,
    __Cr___optional_copy_base_function_fn_0_e64a1, __Cr___optional_copy_base_function_fn_0_ed126,
    __Cr___optional_copy_base_function_fn_0_fdce0, __Cr___optional_destruct_base_48189,
    __Cr___optional_destruct_base_85709, __Cr___optional_move_assign_base_0df29,
    __Cr___optional_move_assign_base_a32dd, __Cr___optional_move_assign_base_function_fn_0_0094f,
    __Cr___optional_move_assign_base_function_fn_0_126d3, __Cr___optional_move_assign_base_function_fn_0_1c2aa,
    __Cr___optional_move_assign_base_function_fn_0_412e9, __Cr___optional_move_assign_base_function_fn_0_49beb,
    __Cr___optional_move_assign_base_function_fn_0_6b195, __Cr___optional_move_assign_base_function_fn_0_7cd99,
    __Cr___optional_move_assign_base_function_fn_0_80680, __Cr___optional_move_assign_base_function_fn_0_9dd51,
    __Cr___optional_move_assign_base_function_fn_0_a6278, __Cr___optional_move_assign_base_function_fn_0_a66d8,
    __Cr___optional_move_assign_base_function_fn_0_bec74, __Cr___optional_move_assign_base_function_fn_0_edbc4,
    __Cr___optional_move_assign_base_function_fn_0_f07ac, __Cr___optional_move_assign_base_function_fn_0_f25de,
    __Cr___optional_move_assign_base_function_fn_0_f40e3, __Cr___optional_move_assign_base_function_fn_0_fd59c,
    __Cr___optional_move_base_function_fn_0_02ecb, __Cr___optional_move_base_function_fn_0_041b3,
    __Cr___optional_move_base_function_fn_0_05980, __Cr___optional_move_base_function_fn_0_05c26,
    __Cr___optional_move_base_function_fn_0_3b50f, __Cr___optional_move_base_function_fn_0_4254d,
    __Cr___optional_move_base_function_fn_0_5708a, __Cr___optional_move_base_function_fn_0_59743,
    __Cr___optional_move_base_function_fn_0_5ce75, __Cr___optional_move_base_function_fn_0_5dff5,
    __Cr___optional_move_base_function_fn_0_61f0d, __Cr___optional_move_base_function_fn_0_8f57a,
    __Cr___optional_move_base_function_fn_0_aeb64, __Cr___optional_move_base_function_fn_0_af260,
    __Cr___optional_move_base_function_fn_0_c7c1e, __Cr___optional_move_base_function_fn_0_d61fb,
    __Cr___optional_move_base_function_fn_0_daac4, __Cr___optional_storage_base_Type_ba89e,
    __Cr___optional_storage_base_function_fn_09bb6, __Cr___optional_storage_base_function_fn_15532,
    __Cr___optional_storage_base_function_fn_1fc40, __Cr___optional_storage_base_function_fn_21f0c,
    __Cr___optional_storage_base_function_fn_3a3a3, __Cr___optional_storage_base_function_fn_4f020,
    __Cr___optional_storage_base_function_fn_5697c, __Cr___optional_storage_base_function_fn_7d85a,
    __Cr___optional_storage_base_function_fn_7e4cb, __Cr___optional_storage_base_function_fn_7f817,
    __Cr___optional_storage_base_function_fn_ac99f, __Cr___optional_storage_base_function_fn_d8adc,
    __Cr___optional_storage_base_function_fn_e6a00, __Cr___optional_storage_base_function_fn_eb569,
    __Cr___optional_storage_base_function_fn_f2428, __Cr___optional_storage_base_function_fn_f4eef,
    __Cr___optional_storage_base_function_fn_ffc03, __Cr_optional_15d95, __Cr_optional_695cf,
    __Cr_optional_function_fn_2e6a5, __Cr_optional_function_fn_4377c, __Cr_optional_function_fn_4b1fc,
    __Cr_optional_function_fn_50f3d, __Cr_optional_function_fn_67f72, __Cr_optional_function_fn_69778,
    __Cr_optional_function_fn_75944, __Cr_optional_function_fn_77e64, __Cr_optional_function_fn_968e4,
    __Cr_optional_function_fn_b643f, __Cr_optional_function_fn_bfe17, __Cr_optional_function_fn_c97fa,
    __Cr_optional_function_fn_cc838, __Cr_optional_function_fn_d5dcc, __Cr_optional_function_fn_dd1ea,
    __Cr_optional_function_fn_ec40c, __Cr_optional_function_fn_ecb0b, __optional_copy_assign_base_04ad,
    __optional_copy_assign_base_1a6c, __optional_copy_assign_base_1bfb, __optional_copy_assign_base_1cc7,
    __optional_copy_assign_base_23bd, __optional_copy_assign_base_243e, __optional_copy_assign_base_5281,
    __optional_copy_assign_base_5474, __optional_copy_assign_base_7178, __optional_copy_assign_base_7f57,
    __optional_copy_assign_base_920b, __optional_copy_assign_base_DictionaryEntry_string_0,
    __optional_copy_assign_base_DictionaryEntry_vector_u8_0, __optional_copy_assign_base_Ptr_0,
    __optional_copy_assign_base_ZoneVector_CopyAssignable_0, __optional_copy_assign_base_ZoneVector_MoveAssignable_0,
    __optional_copy_assign_base_ZoneVector_NotAssignable_0, __optional_copy_assign_base_a816,
    __optional_copy_assign_base_acca, __optional_copy_assign_base_c209, __optional_copy_assign_base_c2d9,
    __optional_copy_assign_base_dd19, __optional_copy_assign_base_f0f6, __optional_copy_assign_base_f6b0,
    __optional_copy_assign_base_string_0, __optional_copy_assign_base_tuple_CopyableAny_0,
    __optional_copy_assign_base_tuple_list_CopyableAny_0, __optional_copy_assign_base_tuple_string_0,
    __optional_copy_assign_base_tuple_tuple_CopyableAny_0, __optional_copy_base_058c, __optional_copy_base_0771,
    __optional_copy_base_0b8a, __optional_copy_base_11c0, __optional_copy_base_1235, __optional_copy_base_1867,
    __optional_copy_base_216e, __optional_copy_base_2377, __optional_copy_base_23fc, __optional_copy_base_32d3,
    __optional_copy_base_3c76, __optional_copy_base_4d1c, __optional_copy_base_52dd, __optional_copy_base_60df,
    __optional_copy_base_6437, __optional_copy_base_6a1d, __optional_copy_base_70a9, __optional_copy_base_73cb,
    __optional_copy_base_7656, __optional_copy_base_7713, __optional_copy_base_7740, __optional_copy_base_7cef,
    __optional_copy_base_8c96, __optional_copy_base_96f0, __optional_copy_base_9b7d, __optional_copy_base_ASTNode_0,
    __optional_copy_base_CodeSpaceWriteScope_0, __optional_copy_base_CopyableAny_0,
    __optional_copy_base_DictionaryEntry_string_0, __optional_copy_base_DictionaryEntry_vector_u8_0,
    __optional_copy_base_HandleScope_0, __optional_copy_base_IRObject_0, __optional_copy_base_Input_0,
    __optional_copy_base_IsolateWrapper_0, __optional_copy_base_PersistentHandlesScope_0, __optional_copy_base_Ptr_0,
    __optional_copy_base_ZoneVector_CopyAssignable_0, __optional_copy_base_ZoneVector_MoveAssignable_0,
    __optional_copy_base_ZoneVector_NotAssignable_0, __optional_copy_base_a803, __optional_copy_base_b640,
    __optional_copy_base_c278, __optional_copy_base_cc07, __optional_copy_base_ce78, __optional_copy_base_d8a0,
    __optional_copy_base_ddce, __optional_copy_base_e144, __optional_copy_base_e344, __optional_copy_base_e3ee,
    __optional_copy_base_e828, __optional_copy_base_e86d, __optional_copy_base_f52b, __optional_copy_base_fc64,
    __optional_copy_base_fe81, __optional_copy_base_feda, __optional_copy_base_list_CopyableAny_0,
    __optional_copy_base_list_ElementOfImplCorpusType_0, __optional_copy_base_list_i32_0,
    __optional_copy_base_list_tuple_string_CopyableAny_0, __optional_copy_base_tuple_CopyableAny_0,
    __optional_copy_base_tuple_CopyableAny_CopyableAny_0, __optional_copy_base_tuple_i32_i32_vector_u8_0,
    __optional_copy_base_tuple_i32_i32_vector_u8_bool_0, __optional_copy_base_tuple_list_CopyableAny_0,
    __optional_copy_base_tuple_list_i32_list_i32_0, __optional_copy_base_tuple_string_0,
    __optional_copy_base_tuple_string_CopyableAny_0, __optional_copy_base_tuple_string_string_0,
    __optional_copy_base_tuple_tuple_CopyableAny_0, __optional_copy_base_tuple_vector_i32_i32_0,
    __optional_copy_base_vector_string_0, __optional_copy_base_vector_u8_0,
    __optional_destruct_base_DictionaryEntry_string_0, __optional_destruct_base_tuple_string_0,
    __optional_destruct_base_tuple_tuple_CopyableAny_0, __optional_move_assign_base_01dc,
    __optional_move_assign_base_1a10, __optional_move_assign_base_30da, __optional_move_assign_base_3fb8,
    __optional_move_assign_base_49fb, __optional_move_assign_base_55de, __optional_move_assign_base_6b1f,
    __optional_move_assign_base_709d, __optional_move_assign_base_7667, __optional_move_assign_base_76bf,
    __optional_move_assign_base_97b9, __optional_move_assign_base_DictionaryEntry_string_0,
    __optional_move_assign_base_DictionaryEntry_vector_u8_0, __optional_move_assign_base_Ptr_0,
    __optional_move_assign_base_ZoneVector_CopyAssignable_0, __optional_move_assign_base_ZoneVector_MoveAssignable_0,
    __optional_move_assign_base_ZoneVector_NotAssignable_0, __optional_move_assign_base_ad9a,
    __optional_move_assign_base_adb3, __optional_move_assign_base_cb29, __optional_move_assign_base_d263,
    __optional_move_assign_base_dafe, __optional_move_assign_base_df90, __optional_move_assign_base_e2f4,
    __optional_move_assign_base_string_0, __optional_move_assign_base_tuple_CopyableAny_0,
    __optional_move_assign_base_tuple_list_CopyableAny_0, __optional_move_assign_base_tuple_string_0,
    __optional_move_assign_base_tuple_tuple_CopyableAny_0, __optional_move_base_033c, __optional_move_base_05eb,
    __optional_move_base_0988, __optional_move_base_0b0c, __optional_move_base_0cf0, __optional_move_base_193f,
    __optional_move_base_1f8a, __optional_move_base_20a9, __optional_move_base_450b, __optional_move_base_47c2,
    __optional_move_base_4ef6, __optional_move_base_4f15, __optional_move_base_5184, __optional_move_base_5320,
    __optional_move_base_5783, __optional_move_base_5ba3, __optional_move_base_6426, __optional_move_base_68d2,
    __optional_move_base_6a5a, __optional_move_base_6d39, __optional_move_base_6f69, __optional_move_base_7014,
    __optional_move_base_712c, __optional_move_base_8618, __optional_move_base_9708, __optional_move_base_97d7,
    __optional_move_base_ASTNode_0, __optional_move_base_CodeSpaceWriteScope_0, __optional_move_base_CopyableAny_0,
    __optional_move_base_DictionaryEntry_string_0, __optional_move_base_DictionaryEntry_vector_u8_0,
    __optional_move_base_HandleScope_0, __optional_move_base_IRObject_0, __optional_move_base_Input_0,
    __optional_move_base_IsolateWrapper_0, __optional_move_base_PersistentHandlesScope_0, __optional_move_base_Ptr_0,
    __optional_move_base_SourceFileMap_0, __optional_move_base_Span_const_IRObject_1,
    __optional_move_base_ZoneVector_CopyAssignable_0, __optional_move_base_ZoneVector_MoveAssignable_0,
    __optional_move_base_ZoneVector_NotAssignable_0, __optional_move_base_a115, __optional_move_base_a36b,
    __optional_move_base_a606, __optional_move_base_a676, __optional_move_base_b5c6, __optional_move_base_ba1d,
    __optional_move_base_bool_1, __optional_move_base_c03d, __optional_move_base_c725, __optional_move_base_ce21,
    __optional_move_base_d134, __optional_move_base_d23c, __optional_move_base_d603, __optional_move_base_dc08,
    __optional_move_base_df00, __optional_move_base_df65, __optional_move_base_e052, __optional_move_base_e6bd,
    __optional_move_base_e83e, __optional_move_base_e903, __optional_move_base_ea11, __optional_move_base_ed0a,
    __optional_move_base_ef49, __optional_move_base_ef52, __optional_move_base_list_CopyableAny_0,
    __optional_move_base_list_ElementOfImplCorpusType_0, __optional_move_base_list_i32_0,
    __optional_move_base_list_tuple_i8_0, __optional_move_base_list_tuple_string_CopyableAny_0,
    __optional_move_base_tuple_CopyableAny_0, __optional_move_base_tuple_CopyableAny_CopyableAny_0,
    __optional_move_base_tuple_i32_i32_vector_u8_0, __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
    __optional_move_base_tuple_list_CopyableAny_0, __optional_move_base_tuple_list_i32_list_i32_0,
    __optional_move_base_tuple_string_0, __optional_move_base_tuple_string_CopyableAny_0,
    __optional_move_base_tuple_string_string_0, __optional_move_base_tuple_tuple_CopyableAny_0,
    __optional_move_base_tuple_vector_i32_i32_0, __optional_move_base_vector_Edge_0, __optional_move_base_vector_i32_0,
    __optional_move_base_vector_string_0, __optional_move_base_vector_u16_0, __optional_move_base_vector_u8_0,
    __optional_storage_base_0265, __optional_storage_base_08e8, __optional_storage_base_0aaf,
    __optional_storage_base_1884, __optional_storage_base_2588, __optional_storage_base_2626,
    __optional_storage_base_2c9d, __optional_storage_base_3141, __optional_storage_base_3e12,
    __optional_storage_base_4445, __optional_storage_base_48e0, __optional_storage_base_58c0,
    __optional_storage_base_5af7, __optional_storage_base_5d93, __optional_storage_base_5ded,
    __optional_storage_base_5e5a, __optional_storage_base_5eee, __optional_storage_base_624d,
    __optional_storage_base_671f, __optional_storage_base_8018, __optional_storage_base_8259,
    __optional_storage_base_8493, __optional_storage_base_9025, __optional_storage_base_94cd,
    __optional_storage_base_977b, __optional_storage_base_99a1, __optional_storage_base_9c54,
    __optional_storage_base_ASTNode, __optional_storage_base_CodeSpaceWriteScope, __optional_storage_base_CopyableAny,
    __optional_storage_base_DictionaryEntry_string, __optional_storage_base_DictionaryEntry_vector_u8,
    __optional_storage_base_HandleScope, __optional_storage_base_Handle_Object, __optional_storage_base_IRObject,
    __optional_storage_base_Input, __optional_storage_base_IsolateWrapper,
    __optional_storage_base_PersistentHandlesScope, __optional_storage_base_Ptr, __optional_storage_base_SourceFileMap,
    __optional_storage_base_Span_const_IRObject, __optional_storage_base_ThreadStackInfo,
    __optional_storage_base_ZoneVector_CopyAssignable, __optional_storage_base_ZoneVector_MoveAssignable,
    __optional_storage_base_ZoneVector_NotAssignable, __optional_storage_base_ZoneVector_Trivial,
    __optional_storage_base_a19d, __optional_storage_base_a543, __optional_storage_base_ac42,
    __optional_storage_base_bb49, __optional_storage_base_bdab, __optional_storage_base_bool,
    __optional_storage_base_c970, __optional_storage_base_cb9a, __optional_storage_base_cf88,
    __optional_storage_base_d215, __optional_storage_base_d835, __optional_storage_base_de59,
    __optional_storage_base_e273, __optional_storage_base_e7a6, __optional_storage_base_f2ae,
    __optional_storage_base_f747, __optional_storage_base_f9ff, __optional_storage_base_fd9a,
    __optional_storage_base_list_CopyableAny, __optional_storage_base_list_ElementOfImplCorpusType,
    __optional_storage_base_list_i32, __optional_storage_base_list_tuple_string_CopyableAny,
    __optional_storage_base_string, __optional_storage_base_string_view, __optional_storage_base_tuple_CopyableAny,
    __optional_storage_base_tuple_CopyableAny_CopyableAny, __optional_storage_base_tuple_i32_i32_vector_u8,
    __optional_storage_base_tuple_i32_i32_vector_u8_bool, __optional_storage_base_tuple_list_CopyableAny,
    __optional_storage_base_tuple_list_i32_list_i32, __optional_storage_base_tuple_string,
    __optional_storage_base_tuple_string_CopyableAny, __optional_storage_base_tuple_string_string,
    __optional_storage_base_tuple_tuple_CopyableAny, __optional_storage_base_tuple_vector_i32_i32,
    __optional_storage_base_vector_string, __optional_storage_base_vector_u8, optional_2a9b, optional_3bdb,
    optional_4a45, optional_4b5b, optional_59f0, optional_5e01, optional_62c6, optional_720b, optional_724d,
    optional_74a2, optional_9d66, optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32,
    optional_DictionaryEntry_vector_u16, optional_DictionaryEntry_vector_u8, optional_Ptr,
    optional_ZoneVector_CopyAssignable, optional_ZoneVector_MoveAssignable, optional_ZoneVector_NotAssignable,
    optional_ZoneVector_Trivial, optional_a01f, optional_b87e, optional_c6bf, optional_cdad, optional_d6a1,
    optional_e311, optional_ef67, optional_string, optional_string_view, optional_tuple_CopyableAny,
    optional_tuple_list_CopyableAny, optional_tuple_string, optional_tuple_tuple_CopyableAny,
};
use crate::lib::__utility::in_place::{in_place, in_place_index_t, in_place_t};
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, vector_IRObject, vector_JsType, vector_i32, vector_map_string_Value, vector_set_i32,
    vector_string, vector_u16, vector_vector_DriverActionSpec, vector_vector_EdgeSpec, vector_vector_FieldType,
    vector_vector_FuzzBinopOp, vector_vector_Module, vector_vector_RecursionGroup, vector_vector_SourceModuleSpec,
    vector_vector_StmtSpec, vector_vector_SubType, vector_vector_ValType, vector_vector_Value, vector_vector_i32,
    vector_vector_u16, vector_vector_u8,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018, tuple_8356, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_b38f, tuple_c20e, tuple_cefd, tuple_d73d, tuple_fff1, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny, tuple_string_string,
    tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
    variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::src::compiler::turboshaft::assembler::CatchScopeImpl;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, HandleScope};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::torque::source_positions::SourceFileMap;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __construct_at_01e1, __construct_at_0411, __construct_at_0886, __construct_at_0a15, __construct_at_0c1d,
    __construct_at_19cc, __construct_at_2305, __construct_at_35db, __construct_at_3e66, __construct_at_40d9,
    __construct_at_468a, __construct_at_4bd4, __construct_at_520f, __construct_at_5248, __construct_at_52ee,
    __construct_at_5890, __construct_at_59ab, __construct_at_5c3e, __construct_at_5fe0, __construct_at_6b4f,
    __construct_at_7318, __construct_at_75fe, __construct_at_7fc3, __construct_at_8895, __construct_at_89f2,
    __construct_at_8ce7, __construct_at_8e0e, __construct_at_96ca, __construct_at_98df,
    __construct_at_ASTNode_ASTNode_ASTNode_ptr, __construct_at_CopyableAny_5543, __construct_at_HandleScope_a21f,
    __construct_at_Handle_Object_e62a, __construct_at_Input_Input_Input_ptr, __construct_at_Input_Input_ref_Input_ptr,
    __construct_at_IsolateWrapper_f099, __construct_at_Ptr_Ptr_Ptr_ptr, __construct_at_SourceFileMap_f8f0,
    __construct_at_ThreadStackInfo_24dd, __construct_at_adde, __construct_at_aeba, __construct_at_b1fe,
    __construct_at_b64b, __construct_at_b6a1, __construct_at_c12b, __construct_at_c1ff, __construct_at_cf6e,
    __construct_at_d750, __construct_at_de13, __construct_at_e467, __construct_at_e614, __construct_at_e731,
    __construct_at_eb5c, __construct_at_f7b6, __construct_at_function_fn_029f, __construct_at_function_fn_10ad,
    __construct_at_function_fn_1ac8, __construct_at_function_fn_1ca9, __construct_at_function_fn_208a,
    __construct_at_function_fn_238e, __construct_at_function_fn_292c, __construct_at_function_fn_2b93,
    __construct_at_function_fn_2bf7, __construct_at_function_fn_3265, __construct_at_function_fn_3471,
    __construct_at_function_fn_3684, __construct_at_function_fn_3960, __construct_at_function_fn_3ac0,
    __construct_at_function_fn_42e0, __construct_at_function_fn_4ac2, __construct_at_function_fn_5276,
    __construct_at_function_fn_58d0, __construct_at_function_fn_5fa1, __construct_at_function_fn_6268,
    __construct_at_function_fn_6bd2, __construct_at_function_fn_7d39, __construct_at_function_fn_80f3,
    __construct_at_function_fn_8833, __construct_at_function_fn_8c64, __construct_at_function_fn_975a,
    __construct_at_function_fn_a630, __construct_at_function_fn_a8c2, __construct_at_function_fn_ac26,
    __construct_at_function_fn_ac5e, __construct_at_function_fn_b138, __construct_at_function_fn_bb2e,
    __construct_at_function_fn_c7e0, __construct_at_function_fn_db06, __construct_at_function_fn_e0c3,
    __construct_at_function_fn_ff84, __construct_at_i32_usize_ref_i32_ptr, __construct_at_string_view_0e96,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30,
};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::ThreadStackInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use rt::offset_of;

impl __Cr___optional_destruct_base_85709<CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_04671(this: *mut Self) {
        if (*this).__engaged_ {
            CopyableAny::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __val_: CopyableAny::internal_new_CopyableAny_ref_11b81(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_CopyableAny(p1: in_place_t, __args: *mut CopyableAny) -> Self {
        Self { __val_: CopyableAny::internal_new_CopyableAny_ref_1c830(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6e386(this: *mut Self) {
        if (*this).__engaged_ {
            CopyableAny::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_DictionaryEntry_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_fd549(this: *mut Self) {
        if (*this).__engaged_ {
            DictionaryEntry::<basic_string<i8>>::internal_dtor_a576f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_DictionaryEntry_string(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        DictionaryEntry::<basic_string<i8>>::internal_ctor_DictionaryEntry_string_ref_722f1(
            &raw mut (*this).__val_,
            __args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_33731(this: *mut Self) {
        if (*this).__engaged_ {
            DictionaryEntry::<basic_string<i8>>::internal_dtor_a576f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<FuzzTestFuzzerImpl_Input> {
    #[inline]
    pub unsafe fn __Cr_dtor_5823a(this: *mut Self) {
        if (*this).__engaged_ {
            FuzzTestFuzzerImpl_Input::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<ASTNode> {
    #[inline]
    pub unsafe fn __Cr_dtor_4dbc7(this: *mut Self) {
        if (*this).__engaged_ {
            ASTNode::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_ASTNode_ref(this: *mut Self, p1: in_place_t, __args: *mut ASTNode) {
        ASTNode::grammar_ctor_ASTNode_ref_b2e0b(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_ASTNode(this: *mut Self, p1: in_place_t, __args: *mut ASTNode) {
        ASTNode::grammar_ctor_ASTNode_ref_82944(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_3eb09(this: *mut Self) {
        if (*this).__engaged_ {
            ASTNode::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<IRObject> {
    #[inline]
    pub unsafe fn __Cr_dtor_6949d(this: *mut Self) {
        if (*this).__engaged_ {
            IRObject::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_IRObject(this: *mut Self, p1: in_place_t, __args: *mut IRObject) {
        IRObject::no_adl_ctor_IRObject_ref_cf82d(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_map_string_Value>> {
    #[inline]
    pub unsafe fn __Cr_dtor_09a28(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_map_string_Value>>::__Cr_dtor_b3b58(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_set_i32>> {
    #[inline]
    pub unsafe fn __Cr_dtor_fc3ad(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_set_i32>>::__Cr_dtor_84df3(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_string>> {
    #[inline]
    pub unsafe fn __Cr_dtor_3fe2f(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_string>>::__Cr_dtor_a99a7(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_a4f54(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_string>>::__Cr_dtor_a99a7(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Value>> {
    #[inline]
    pub unsafe fn __Cr_dtor_f918c(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_Value>>::__Cr_dtor_cde0d(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_i32>> {
    #[inline]
    pub unsafe fn __Cr_dtor_1c392(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_dtor_f21ab(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_cd5d6(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_dtor_f21ab(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4d9cc(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_dtor_ec233(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_15226(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_dtor_3c874(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b330b(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_dtor_ec233(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u16>> {
    #[inline]
    pub unsafe fn __Cr_dtor_1703b(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_dtor_fd2cf(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_3a3ee(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_dtor_fd2cf(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_DriverActionSpec>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b92fc(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>::__Cr_dtor_b8bdb(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_EdgeSpec>> {
    #[inline]
    pub unsafe fn __Cr_dtor_2851c(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_EdgeSpec>>::__Cr_dtor_9bed1(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>> {
    #[inline]
    pub unsafe fn __Cr_dtor_214f4(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>::__Cr_dtor_b23df(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_StmtSpec>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7c01a(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_StmtSpec>>::__Cr_dtor_4a5cc(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_f98b3(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>::__Cr_dtor_b8bab(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FieldType>> {
    #[inline]
    pub unsafe fn __Cr_dtor_957ea(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_FieldType>>::__Cr_dtor_83280(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Module>> {
    #[inline]
    pub unsafe fn __Cr_dtor_cf13e(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_Module>>::__Cr_dtor_5a5ec(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_RecursionGroup>> {
    #[inline]
    pub unsafe fn __Cr_dtor_da15e(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_RecursionGroup>>::__Cr_dtor_e761d(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_SubType>> {
    #[inline]
    pub unsafe fn __Cr_dtor_eb5ce(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_SubType>>::__Cr_dtor_ffb95(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_ValType>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5f66(this: *mut Self) {
        if (*this).__engaged_ {
            <__Cr_function_703b7<*mut vector_vector_ValType>>::__Cr_dtor_c7d02(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<list_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_970d5(this: *mut Self) {
        if (*this).__engaged_ {
            list_CopyableAny::__Cr_dtor_47ce2(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, __args: *mut list_CopyableAny) {
        list_CopyableAny::ctor_list_CopyableAny_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_faded(this: *mut Self) {
        if (*this).__engaged_ {
            list_CopyableAny::__Cr_dtor_47ce2(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<list_6dd3> {
    #[inline]
    pub unsafe fn __Cr_dtor_38591(this: *mut Self) {
        if (*this).__engaged_ {
            list_6dd3::__Cr_dtor_335b2(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_49a9(this: *mut Self, p1: in_place_t, __args: *mut list_6dd3) {
        list_6dd3::ctor_list_6dd3_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_3d3ef(this: *mut Self) {
        if (*this).__engaged_ {
            list_6dd3::__Cr_dtor_335b2(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_af688(this: *mut Self) {
        if (*this).__engaged_ {
            list_tuple_string_CopyableAny::__Cr_dtor_f588a(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_5099(this: *mut Self, p1: in_place_t, __args: *mut list_tuple_string_CopyableAny) {
        list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<list_c7b7> {
    #[inline]
    pub unsafe fn __Cr_dtor_cbe1f(this: *mut Self) {
        if (*this).__engaged_ {
            list_c7b7::__Cr_dtor_9e5d6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_dd84(this: *mut Self, p1: in_place_t, __args: *mut list_c7b7) {
        list_c7b7::ctor_list_c7b7_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_0a8a4(this: *mut Self) {
        if (*this).__engaged_ {
            list_c7b7::__Cr_dtor_9e5d6(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<list_24c3> {
    #[inline]
    pub unsafe fn __Cr_dtor_9542d(this: *mut Self) {
        if (*this).__engaged_ {
            list_24c3::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_d383(this: *mut Self, p1: in_place_t, __args: *mut list_24c3) {
        list_24c3::__Cr_ctor_list_24c3_ref_889f8(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_b516(this: *mut Self, p1: in_place_t, __args: *mut list_24c3) {
        list_24c3::__Cr_ctor_list_24c3_ref_6e85b(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_69445(this: *mut Self) {
        if (*this).__engaged_ {
            list_24c3::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda> {
    #[inline]
    pub unsafe fn __Cr_dtor_27e7f(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_7dda::__Cr_dtor_65ed1(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_a101(p1: in_place_t, __args: *mut tuple_CopyableAny_7dda) -> Self {
        Self { __val_: tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_f57c7(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_679f(p1: in_place_t, __args: *mut tuple_CopyableAny_7dda) -> Self {
        Self { __val_: tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_45226(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_7dda::__Cr_dtor_65ed1(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_CopyableAny_aefe> {
    #[inline]
    pub unsafe fn __Cr_dtor_60717(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_aefe::__Cr_dtor_2c7e4(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_2176(p1: in_place_t, __args: *mut tuple_CopyableAny_aefe) -> Self {
        Self { __val_: tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_00fcb(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_e894(p1: in_place_t, __args: *mut tuple_CopyableAny_aefe) -> Self {
        Self { __val_: tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_5bd71(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_aefe::__Cr_dtor_2c7e4(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_19aaf(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_CopyableAny::__Cr_dtor_abd5e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_cca2(p1: in_place_t, __args: *mut tuple_CopyableAny_CopyableAny) -> Self {
        Self {
            __val_: tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_02ceb(__args),
            __engaged_: true,
        }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_CopyableAny(
        p1: in_place_t,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            __val_: tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(__args),
            __engaged_: true,
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_d201a(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_CopyableAny_CopyableAny::__Cr_dtor_abd5e(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_dtor_02b41(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<CopyableAny>::__Cr_dtor_3c021(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_ref(p1: in_place_t, __args: *mut __Cr_tuple_39ed7<CopyableAny>) -> Self {
        Self { __val_: __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_f755c(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny(p1: in_place_t, __args: *mut __Cr_tuple_39ed7<CopyableAny>) -> Self {
        Self { __val_: __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_a8ca5(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_19f50(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<CopyableAny>::__Cr_dtor_3c021(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_b38f> {
    #[inline]
    pub unsafe fn __Cr_dtor_01c71(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_b38f::__Cr_dtor_73e3b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_295c(p1: in_place_t, __args: *mut tuple_b38f) -> Self {
        Self { __val_: tuple_b38f::__Cr_new_tuple_b38f_ref_f6742(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_d3e1(p1: in_place_t, __args: *mut tuple_b38f) -> Self {
        Self { __val_: tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_1705> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5953(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_1705::__Cr_dtor_77a86(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_1315(p1: in_place_t, __args: *mut tuple_1705) -> Self {
        Self { __val_: tuple_1705::__Cr_new_tuple_1705_ref_6dc64(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_8344(p1: in_place_t, __args: *mut tuple_1705) -> Self {
        Self { __val_: tuple_1705::__Cr_new_tuple_1705_ref_89fd7(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_c20e> {
    #[inline]
    pub unsafe fn __Cr_dtor_e009d(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_c20e::__Cr_dtor_ef013(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_5d18(p1: in_place_t, __args: *mut tuple_c20e) -> Self {
        Self { __val_: tuple_c20e::__Cr_new_tuple_c20e_ref_b4dfc(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_93f3(p1: in_place_t, __args: *mut tuple_c20e) -> Self {
        Self { __val_: tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_5abf> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a527(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_5abf::__Cr_dtor_f6581(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_35b0(p1: in_place_t, __args: *mut tuple_5abf) -> Self {
        Self { __val_: tuple_5abf::__Cr_new_tuple_5abf_ref_c892a(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_f576(p1: in_place_t, __args: *mut tuple_5abf) -> Self {
        Self { __val_: tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_8723> {
    #[inline]
    pub unsafe fn __Cr_dtor_b42ee(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_8723::__Cr_dtor_72d57(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_c9ca(this: *mut Self, p1: in_place_t, __args: *mut tuple_8723) {
        tuple_8723::__Cr_ctor_tuple_8723_ref_5f181(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_09b1(this: *mut Self, p1: in_place_t, __args: *mut tuple_8723) {
        tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_292b> {
    #[inline]
    pub unsafe fn __Cr_dtor_9249c(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_292b::__Cr_dtor_b6111(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_305c(p1: in_place_t, __args: *mut tuple_292b) -> Self {
        Self { __val_: tuple_292b::__Cr_new_tuple_292b_ref_0da78(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_fd36(p1: in_place_t, __args: *mut tuple_292b) -> Self {
        Self { __val_: tuple_292b::__Cr_new_tuple_292b_ref_3a25d(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_6674a(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_ASTNode_CopyableAny_CopyableAny::__Cr_dtor_88a9f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_c44e(this: *mut Self, p1: in_place_t, __args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_113fd(
            &raw mut (*this).__val_,
            __args,
        );
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_b415(this: *mut Self, p1: in_place_t, __args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(
            &raw mut (*this).__val_,
            __args,
        );
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn __Cr_dtor_4fae8(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_i32_i32_vector_u8_bool::__Cr_dtor_38b9f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_bool_ref_in_place_t_tuple_i32_i32_vector_u8_bool_ref_96_5a07c(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_i32_i32_vector_u8_bool,
    ) {
        tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_bool_ref_in_place_t_tuple_i32_i32_vector_u8_bool_ref_96_43924(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool(p1: in_place_t, __args: *mut tuple_i32_i32_vector_u8_bool) -> Self {
        Self { __val_: tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_ref(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn __Cr_dtor_f4a11(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_i32_i32_vector_u8::__Cr_dtor_2d5ca(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_ref_in_place_t_tuple_i32_i32_vector_u8_ref_96_6e24a(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_i32_i32_vector_u8,
    ) {
        tuple_i32_i32_vector_u8::ctor_tuple_i32_i32_vector_u8_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_ref_in_place_t_tuple_i32_i32_vector_u8_ref_96_e7a1a(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_i32_i32_vector_u8,
    ) {
        tuple_i32_i32_vector_u8::ctor_tuple_i32_i32_vector_u8_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8(p1: in_place_t, __args: *mut tuple_i32_i32_vector_u8) -> Self {
        Self { __val_: tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_ref(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_dtor_106c4(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<list_CopyableAny>::__Cr_dtor_987c6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __Cr_tuple_39ed7::<list_CopyableAny>::ctor_tuple_list_CopyableAny_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_04f5b(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_list_i32_list_i32::__Cr_dtor_9cc93(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_list_i32_list_i32,
    ) {
        tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_f1df1(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32(this: *mut Self, p1: in_place_t, __args: *mut tuple_list_i32_list_i32) {
        tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_fff1> {
    #[inline]
    pub unsafe fn __Cr_dtor_d0a79(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_fff1::__Cr_dtor_795da(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_b5cb(this: *mut Self, p1: in_place_t, __args: *mut tuple_fff1) {
        tuple_fff1::__Cr_ctor_tuple_fff1_ref_617e5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_db3a(this: *mut Self, p1: in_place_t, __args: *mut tuple_fff1) {
        tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_da821(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_fff1::__Cr_dtor_795da(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8cfd3(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::__Cr_dtor_3876e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_758f(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_tuple_list_tuple_string_CopyableAny_ref(
            &raw mut (*this).__val_,
            __args,
        );
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_4b37> {
    #[inline]
    pub unsafe fn __Cr_dtor_68986(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_4b37::__Cr_dtor_e0165(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_c563(this: *mut Self, p1: in_place_t, __args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_7394(this: *mut Self, p1: in_place_t, __args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_7018> {
    #[inline]
    pub unsafe fn __Cr_dtor_1118a(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_7018::__Cr_dtor_2229c(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_0b9d(this: *mut Self, p1: in_place_t, __args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_0fd4(this: *mut Self, p1: in_place_t, __args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>> {
    #[inline]
    pub unsafe fn __Cr_dtor_56112(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<list_c801>::__Cr_dtor_33bbd(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_fb68(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<list_c801>) {
        __Cr_tuple_39ed7::<list_c801>::ctor_tuple_a178_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_5bd2> {
    #[inline]
    pub unsafe fn __Cr_dtor_a7161(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_5bd2::__Cr_dtor_8935c(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_4d80(this: *mut Self, p1: in_place_t, __args: *mut tuple_5bd2) {
        tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_8f14c(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_67c9(this: *mut Self, p1: in_place_t, __args: *mut tuple_5bd2) {
        tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>> {
    #[inline]
    pub unsafe fn __Cr_dtor_280fa(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<list_24c3>::__Cr_dtor_2724b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_258c(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<list_24c3>) {
        __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_05ed5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_d5a2(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<list_24c3>) {
        __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_da1a7(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_dtor_87610(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_string_CopyableAny::__Cr_dtor_b3680(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_string_CopyableAny,
    ) {
        tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_string_CopyableAny,
    ) {
        tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_string_string> {
    #[inline]
    pub unsafe fn __Cr_dtor_a2d36(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_string_string::__Cr_dtor_2bba3(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_string_ref_in_place_t_tuple_string_string_ref_96_ab3cd(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_string_string,
    ) {
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_f5f54(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_string_ref_in_place_t_tuple_string_string_ref_96_a7ea2(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_string_string,
    ) {
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_f5f54(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_string(this: *mut Self, p1: in_place_t, __args: *mut tuple_string_string) {
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_tuple_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_80934(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_dtor_2d73a(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_ref_in_place_t_tuple_string_ref_96_82ddb(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_07300(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_ref_in_place_t_tuple_string_ref_96_71c33(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_07300(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_tuple_string(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_0aaaf(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_8356> {
    #[inline]
    pub unsafe fn __Cr_dtor_f1ce9(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_8356::__Cr_dtor_df4f6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_8b54(p1: in_place_t, __args: *mut tuple_8356) -> Self {
        Self { __val_: tuple_8356::__Cr_new_tuple_8356_ref_601f6(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_d748(p1: in_place_t, __args: *mut tuple_8356) -> Self {
        Self { __val_: tuple_8356::__Cr_new_tuple_8356_ref_70492(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_tuple_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_34a32(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_1737f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_tuple_tuple_CopyableAny_ref(
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            __val_: __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_3e027(
                __args,
            ),
            __engaged_: true,
        }
    }

    #[inline]
    pub unsafe fn new_tuple_tuple_CopyableAny(
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            __val_: __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(
                __args,
            ),
            __engaged_: true,
        }
    }
}

impl __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline]
    pub unsafe fn __Cr_dtor_5f06d(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_tuple_39ed7::<tuple_fff1>::__Cr_dtor_a6ef5(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_c03f(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_3f4db(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_af10(this: *mut Self, p1: in_place_t, __args: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_9f9d3(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_d73d> {
    #[inline]
    pub unsafe fn __Cr_dtor_4266b(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_d73d::__Cr_dtor_7c047(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_497a(this: *mut Self, p1: in_place_t, __args: *mut tuple_d73d) {
        tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_1e46(this: *mut Self, p1: in_place_t, __args: *mut tuple_d73d) {
        tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_b8d1c(this: *mut Self) {
        if (*this).__engaged_ {
            tuple_vector_i32_i32::__Cr_dtor_7580d(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_vector_i32_i32_ref_in_place_t_tuple_vector_i32_i32_ref_96_344d2(
        this: *mut Self,
        p1: in_place_t,
        __args: *const tuple_vector_i32_i32,
    ) {
        tuple_vector_i32_i32::ctor_tuple_vector_i32_i32_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_vector_i32_i32_ref_in_place_t_tuple_vector_i32_i32_ref_96_a99ac(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut tuple_vector_i32_i32,
    ) {
        tuple_vector_i32_i32::ctor_tuple_vector_i32_i32_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32(p1: in_place_t, __args: *mut tuple_vector_i32_i32) -> Self {
        Self { __val_: tuple_vector_i32_i32::new_tuple_vector_i32_i32_ref(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04> {
    #[inline]
    pub unsafe fn __Cr_dtor_d99c7(this: *mut Self) {
        if (*this).__engaged_ {
            variant_CopyableAny_dc04::__Cr_dtor_3abf6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_104a(this: *mut Self, p1: in_place_t, __args: *mut variant_CopyableAny_dc04) {
        variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_2972(this: *mut Self, p1: in_place_t, __args: *mut variant_CopyableAny_dc04) {
        variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_e75e7(this: *mut Self) {
        if (*this).__engaged_ {
            variant_CopyableAny_dc04::__Cr_dtor_3abf6(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<variant_CopyableAny_f486> {
    #[inline]
    pub unsafe fn __Cr_dtor_08804(this: *mut Self) {
        if (*this).__engaged_ {
            variant_CopyableAny_f486::__Cr_dtor_d8613(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_5f5d(this: *mut Self, p1: in_place_t, __args: *mut variant_CopyableAny_f486) {
        variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_29f2(this: *mut Self, p1: in_place_t, __args: *mut variant_CopyableAny_f486) {
        variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_10540(this: *mut Self) {
        if (*this).__engaged_ {
            variant_CopyableAny_f486::__Cr_dtor_d8613(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<variant_d3fa> {
    #[inline]
    pub unsafe fn __Cr_dtor_aea2e(this: *mut Self) {
        if (*this).__engaged_ {
            variant_d3fa::__Cr_dtor_23405(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_1a62(this: *mut Self, p1: in_place_t, __args: *mut variant_d3fa) {
        variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_1f59(this: *mut Self, p1: in_place_t, __args: *mut variant_d3fa) {
        variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_964b5(this: *mut Self) {
        if (*this).__engaged_ {
            variant_d3fa::__Cr_dtor_23405(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<variant_e1d0> {
    #[inline]
    pub unsafe fn __Cr_dtor_53916(this: *mut Self) {
        if (*this).__engaged_ {
            variant_e1d0::__Cr_dtor_9b7cf(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_085e(this: *mut Self, p1: in_place_t, __args: *mut variant_e1d0) {
        variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_738e(this: *mut Self, p1: in_place_t, __args: *mut variant_e1d0) {
        variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_afc80(this: *mut Self) {
        if (*this).__engaged_ {
            variant_e1d0::__Cr_dtor_9b7cf(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<variant_00fe> {
    #[inline]
    pub unsafe fn __Cr_dtor_cfd31(this: *mut Self) {
        if (*this).__engaged_ {
            variant_00fe::__Cr_dtor_8283d(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_28c1(this: *mut Self, p1: in_place_t, __args: *mut variant_00fe) {
        variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_2ac8(this: *mut Self, p1: in_place_t, __args: *mut variant_00fe) {
        variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<variant_37e9> {
    #[inline]
    pub unsafe fn __Cr_dtor_e3161(this: *mut Self) {
        if (*this).__engaged_ {
            variant_37e9::__Cr_dtor_91a2f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_7c4d(this: *mut Self, p1: in_place_t, __args: *mut variant_37e9) {
        variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_6e2f(this: *mut Self, p1: in_place_t, __args: *mut variant_37e9) {
        variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_5edb0(this: *mut Self) {
        if (*this).__engaged_ {
            variant_37e9::__Cr_dtor_91a2f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<vector_string> {
    #[inline]
    pub unsafe fn __Cr_dtor_fdf29(this: *mut Self) {
        if (*this).__engaged_ {
            vector_string::__Cr_dtor_617c0(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<IsolateWrapper> {
    #[inline]
    pub unsafe fn __Cr_dtor_8cd3e(this: *mut Self) {
        if (*this).__engaged_ {
            IsolateWrapper::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_59daf(this: *mut Self) {
        if (*this).__engaged_ {
            IsolateWrapper::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CppGCManaged_Ptr<NativeModule>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8520d(this: *mut Self) {
        if (*this).__engaged_ {
            CppGCManaged_Ptr::<NativeModule>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_44eb9(this: *mut Self) {
        if (*this).__engaged_ {
            CppGCManaged_Ptr::<NativeModule>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<HandleScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_1d75e(this: *mut Self) {
        if (*this).__engaged_ {
            HandleScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_39bc5(this: *mut Self) {
        if (*this).__engaged_ {
            HandleScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<PersistentHandlesScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_700ba(this: *mut Self) {
        if (*this).__engaged_ {
            PersistentHandlesScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_481df(this: *mut Self) {
        if (*this).__engaged_ {
            PersistentHandlesScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ZoneVector<CopyAssignable>> {
    #[inline]
    pub unsafe fn __Cr_dtor_37f42(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<CopyAssignable>::internal_dtor_43d6a(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_2dfe1(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<CopyAssignable>::internal_dtor_43d6a(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ZoneVector<MoveAssignable>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e48dc(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<MoveAssignable>::internal_dtor_250b5(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_d4347(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<MoveAssignable>::internal_dtor_250b5(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ZoneVector<NotAssignable>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6b632(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<NotAssignable>::internal_dtor_73458(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6ceb6(this: *mut Self) {
        if (*this).__engaged_ {
            ZoneVector::<NotAssignable>::internal_dtor_73458(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_edd0>> {
    #[inline]
    pub unsafe fn __Cr_dtor_4c68e(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_edd0>::turboshaft_dtor_fdfeb(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_46b27(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_edd0>::turboshaft_dtor_fdfeb(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d67f>> {
    #[inline]
    pub unsafe fn __Cr_dtor_fe646(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_d67f>::turboshaft_dtor_6be01(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_7f991(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_d67f>::turboshaft_dtor_6be01(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1320>> {
    #[inline]
    pub unsafe fn __Cr_dtor_595e0(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_1320>::turboshaft_dtor_2b5bb(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_fb6eb(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_1320>::turboshaft_dtor_2b5bb(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7f3a>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e5ecf(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_7f3a>::turboshaft_dtor_bf1f2(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_85cb9(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_7f3a>::turboshaft_dtor_bf1f2(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f472>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6a792(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_f472>::turboshaft_dtor_6679e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_eea38(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_f472>::turboshaft_dtor_6679e(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_accf>> {
    #[inline]
    pub unsafe fn __Cr_dtor_ad6b0(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_accf>::turboshaft_dtor_d9ff3(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_56220(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_accf>::turboshaft_dtor_d9ff3(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_fe30>> {
    #[inline]
    pub unsafe fn __Cr_dtor_606f6(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_fe30>::turboshaft_dtor_c731e(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_1568a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_fe30>::turboshaft_dtor_c731e(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7f465(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_LoopPeelingReducer>::turboshaft_dtor_fea4a(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_fec07(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_LoopPeelingReducer>::turboshaft_dtor_fea4a(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_04bb>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e1583(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_04bb>::turboshaft_dtor_1f1c4(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_8e41b(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_04bb>::turboshaft_dtor_1f1c4(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_01e4>> {
    #[inline]
    pub unsafe fn __Cr_dtor_0d720(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_01e4>::turboshaft_dtor_e578f(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_827b9(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_01e4>::turboshaft_dtor_e578f(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_4f84>> {
    #[inline]
    pub unsafe fn __Cr_dtor_a780c(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_4f84>::turboshaft_dtor_275a6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c315f(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_4f84>::turboshaft_dtor_275a6(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_79d5>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6ad01(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_79d5>::turboshaft_dtor_966e6(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_1608a(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_79d5>::turboshaft_dtor_966e6(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f4d1>> {
    #[inline]
    pub unsafe fn __Cr_dtor_8c1ed(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_f4d1>::turboshaft_dtor_d4085(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0577d(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_f4d1>::turboshaft_dtor_d4085(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d259>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e8604(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_d259>::turboshaft_dtor_0df52(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_70712(this: *mut Self) {
        if (*this).__engaged_ {
            CatchScopeImpl::<Assembler_GraphVisitor_d259>::turboshaft_dtor_0df52(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<CodeSpaceWriteScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_a1201(this: *mut Self) {
        if (*this).__engaged_ {
            CodeSpaceWriteScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0bada(this: *mut Self) {
        if (*this).__engaged_ {
            CodeSpaceWriteScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<list_ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn ctor_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut list_ElementOfImplCorpusType,
    ) {
        list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<list_i32> {
    #[inline]
    pub unsafe fn ctor_list_i32_ref(this: *mut Self, p1: in_place_t, __args: *mut list_i32) {
        list_i32::ctor_list_i32_ref(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<vector_JsType> {
    #[inline]
    pub unsafe fn __Cr_ctor_vector_u8_ref_in_place_t_vector_u8_ref_96_9f1e6(
        this: *mut Self,
        p1: in_place_t,
        __args: *const vector_JsType,
    ) {
        vector_JsType::__Cr_ctor_T_02379(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_u8_ref_in_place_t_vector_u8_ref_96_7d9aa(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut vector_JsType,
    ) {
        vector_JsType::__Cr_ctor_T_02379(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_48189<Span<IRObject>> {
    #[inline]
    pub unsafe fn new_vector_IRObject_ref(p1: in_place_t, __args: *const vector_IRObject) -> Self {
        Self { __val_: <Span<IRObject>>::new_T_247(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<bool> {
    #[inline]
    pub unsafe fn new___bit_reference_vector_bool_1(p1: in_place_t, __args: __bit_reference<vector_bool>) -> Self {
        Self { __val_: __args.to_bool(), __engaged_: true }
    }
}

impl __optional_storage_base_Span_const_IRObject {
    #[inline]
    pub unsafe fn new_in_place_t_vector_IRObject_ref(p1: in_place_t, p2: *const vector_IRObject) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<Span<IRObject>>::new_vector_IRObject_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_bool {
    #[inline]
    pub unsafe fn new_in_place_t___bit_reference_vector_bool_1_ref(
        p1: in_place_t,
        p2: __bit_reference<vector_bool>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<bool>::new___bit_reference_vector_bool_1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_a19f7(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<CopyableAny>::new_CopyableAny(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_03ac4(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<CopyableAny>::new_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2f6e7(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CopyableAny>::__Cr_dtor_04671(
            this as *mut __Cr___optional_destruct_base_85709<CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn __construct_CopyableAny(this: *mut Self, __args: *mut CopyableAny) {
        __construct_at_CopyableAny_5543(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DictionaryEntry_string {
    #[inline]
    pub unsafe fn ctor_in_place_t_DictionaryEntry_string_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __optional_destruct_base_DictionaryEntry_string_0::ctor_DictionaryEntry_string(
            this as *mut __optional_destruct_base_DictionaryEntry_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7c7f(this: *mut Self) {
        __optional_destruct_base_DictionaryEntry_string_0::__Cr_dtor_fd549(
            this as *mut __optional_destruct_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __construct_DictionaryEntry_string_ref(
        this: *mut Self,
        __args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        __construct_at_75fe(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_DictionaryEntry_string(this: *mut Self, __args: *mut DictionaryEntry<basic_string<i8>>) {
        __construct_at_468a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_13fa(this: *mut Self, __opt: *const __optional_copy_base_DictionaryEntry_string_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_DictionaryEntry_string_ref(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_370f(this: *mut Self, __opt: *mut __optional_move_base_DictionaryEntry_string_0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_DictionaryEntry_string(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_0ac4(
        this: *mut Self,
        __opt: *mut __optional_move_assign_base_DictionaryEntry_string_0,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                DictionaryEntry::<basic_string<i8>>::internal_op_assign_DictionaryEntry_string_ref_ce695(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_DictionaryEntry_string_0::__Cr_reset_33731(
                this as *mut __optional_destruct_base_DictionaryEntry_string_0,
            );
        } else {
            Self::__construct_DictionaryEntry_string(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_Input {
    #[inline]
    pub unsafe fn __Cr_dtor_07e2c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<FuzzTestFuzzerImpl_Input>::__Cr_dtor_5823a(
            this as *mut __Cr___optional_destruct_base_85709<FuzzTestFuzzerImpl_Input>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Input_ref(this: *mut Self, __args: *const FuzzTestFuzzerImpl_Input) {
        __construct_at_Input_Input_ref_Input_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_Input(this: *mut Self, __args: *mut FuzzTestFuzzerImpl_Input) {
        __construct_at_Input_Input_Input_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ASTNode {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_617b9(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __Cr___optional_destruct_base_85709::<ASTNode>::ctor_ASTNode_ref(
            this as *mut __Cr___optional_destruct_base_85709<ASTNode>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_8fb7d(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __Cr___optional_destruct_base_85709::<ASTNode>::ctor_ASTNode(
            this as *mut __Cr___optional_destruct_base_85709<ASTNode>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ad26c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ASTNode>::__Cr_dtor_4dbc7(
            this as *mut __Cr___optional_destruct_base_85709<ASTNode>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ASTNode(this: *mut Self, __args: *mut ASTNode) {
        __construct_at_ASTNode_ASTNode_ASTNode_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from___optional_move_base_ASTNode_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_ASTNode_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_ASTNode(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_1b54(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                ASTNode::grammar_op_assign_ASTNode_ref_b7920(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<ASTNode>::__Cr_reset_3eb09(
                this as *mut __Cr___optional_destruct_base_85709<ASTNode>,
            );
        } else {
            Self::__construct_ASTNode(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_IRObject {
    #[inline]
    pub unsafe fn ctor_in_place_t_IRObject_ref(this: *mut Self, p1: in_place_t, p2: *mut IRObject) {
        __Cr___optional_destruct_base_85709::<IRObject>::ctor_IRObject(
            this as *mut __Cr___optional_destruct_base_85709<IRObject>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a88f7(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<IRObject>::__Cr_dtor_6949d(
            this as *mut __Cr___optional_destruct_base_85709<IRObject>,
        );
    }
}

impl __Cr___optional_storage_base_function_fn_e6a00 {
    #[inline]
    pub unsafe fn __Cr_dtor_11666(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_map_string_Value>>::__Cr_dtor_09a28(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_map_string_Value>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_84394(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_map_string_Value>,
    ) {
        __construct_at_function_fn_975a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_8ba03(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_map_string_Value>,
    ) {
        __construct_at_function_fn_6bd2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_5259(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_98950) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_84394(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_2f4e(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_aeb64) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_8ba03(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_5697c {
    #[inline]
    pub unsafe fn __Cr_dtor_aebff(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_set_i32>>::__Cr_dtor_fc3ad(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_set_i32>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_4f953(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_set_i32>,
    ) {
        __construct_at_function_fn_5fa1(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_ddc70(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_set_i32>,
    ) {
        __construct_at_function_fn_e0c3(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_4a44(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_ed126) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_4f953(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_1b86(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_d61fb) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_ddc70(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_3a3a3 {
    #[inline]
    pub unsafe fn __Cr_dtor_1fe56(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_string>>::__Cr_dtor_3fe2f(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_string>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_c2daa(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_string>,
    ) {
        __construct_at_function_fn_2bf7(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_4d6a5(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_string>,
    ) {
        __construct_at_function_fn_10ad(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_5c4e(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_333c5) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_c2daa(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_7038(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_05980) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_4d6a5(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_21f0c {
    #[inline]
    pub unsafe fn __Cr_dtor_2ea46(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_Value>>::__Cr_dtor_f918c(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Value>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_ff83a(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_Value>,
    ) {
        __construct_at_function_fn_ac5e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_fa439(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_Value>,
    ) {
        __construct_at_function_fn_292c(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_3a11(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_4626c) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_ff83a(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_f0cf(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_05c26) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_fa439(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_f2428 {
    #[inline]
    pub unsafe fn __Cr_dtor_60d6c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_dtor_1c392(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_i32>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_1977c(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_i32>,
    ) {
        __construct_at_function_fn_c7e0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_31ed8(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_i32>,
    ) {
        __construct_at_function_fn_1ac8(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_6708(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_fdce0) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_1977c(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_1f55(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_041b3) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_31ed8(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_ffc03 {
    #[inline]
    pub unsafe fn __Cr_dtor_c794a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_dtor_4d9cc(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u8>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b66ba(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_dtor_15226(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u8>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_ce1f2(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_u8>,
    ) {
        __construct_at_function_fn_ff84(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_6b4a6(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    ) {
        __construct_at_function_fn_b138(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_da655(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_u8>,
    ) {
        __construct_at_function_fn_bb2e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_e6d1e(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_u8>,
    ) {
        __construct_at_function_fn_8833(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_c4ab(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_158eb) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_ce1f2(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_f004(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_59743) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_6b4a6(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_ce7d(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_158eb) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_da655(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_8483(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_59743) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_e6d1e(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_eb569 {
    #[inline]
    pub unsafe fn __Cr_dtor_f9ca1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_dtor_1703b(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u16>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_db83c(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_u16>,
    ) {
        __construct_at_function_fn_3960(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_8f097(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_u16>,
    ) {
        __construct_at_function_fn_208a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_1666(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_e64a1) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_db83c(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_6583(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_5708a) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_8f097(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_d8adc {
    #[inline]
    pub unsafe fn __Cr_dtor_8f98e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>::__Cr_dtor_b92fc(this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_DriverActionSpec>>);
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_f268b(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
    ) {
        __construct_at_function_fn_3684(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_b8eb4(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_DriverActionSpec>,
    ) {
        __construct_at_function_fn_7d39(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_0495(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_c2227) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_f268b(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_c16b(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_61f0d) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_b8eb4(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_7f817 {
    #[inline]
    pub unsafe fn __Cr_dtor_bc0c7(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_EdgeSpec>>::__Cr_dtor_2851c(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_EdgeSpec>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_d6316(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
    ) {
        __construct_at_function_fn_029f(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_3f740(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_EdgeSpec>,
    ) {
        __construct_at_function_fn_80f3(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_9da1(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_2f09f) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_d6316(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_b4df(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_4254d) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_3f740(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_09bb6 {
    #[inline]
    pub unsafe fn __Cr_dtor_55124(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>::__Cr_dtor_214f4(this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_SourceModuleSpec>>);
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_7c4fe(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
    ) {
        __construct_at_function_fn_3ac0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_05ac3(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_SourceModuleSpec>,
    ) {
        __construct_at_function_fn_42e0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_b547(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_4c10d) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_7c4fe(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_b594(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_8f57a) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_05ac3(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_7e4cb {
    #[inline]
    pub unsafe fn __Cr_dtor_408c2(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_StmtSpec>>::__Cr_dtor_7c01a(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_StmtSpec>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_e48ba(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_StmtSpec>,
    ) {
        __construct_at_function_fn_db06(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_05848(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_StmtSpec>,
    ) {
        __construct_at_function_fn_a630(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_e225(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_93c9a) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_e48ba(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_3a04(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_daac4) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_05848(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_7d85a {
    #[inline]
    pub unsafe fn __Cr_dtor_b7d43(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>::__Cr_dtor_f98b3(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_404ee(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
    ) {
        __construct_at_function_fn_ac26(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_26df7(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_FuzzBinopOp>,
    ) {
        __construct_at_function_fn_a8c2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_40f1(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_929c3) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_404ee(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_7f50(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_c7c1e) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_26df7(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_ac99f {
    #[inline]
    pub unsafe fn __Cr_dtor_e9d25(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_FieldType>>::__Cr_dtor_957ea(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FieldType>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_d2462(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_FieldType>,
    ) {
        __construct_at_function_fn_6268(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_28aa3(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_FieldType>,
    ) {
        __construct_at_function_fn_8c64(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_864e(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_bc7b8) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_d2462(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_3433(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_3b50f) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_28aa3(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_1fc40 {
    #[inline]
    pub unsafe fn __Cr_dtor_91dd9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_Module>>::__Cr_dtor_cf13e(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Module>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_68d47(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_Module>,
    ) {
        __construct_at_function_fn_3471(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_d06e2(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_Module>,
    ) {
        __construct_at_function_fn_238e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_3e8d(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_6a44d) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_68d47(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_1519(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_5dff5) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_d06e2(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_f4eef {
    #[inline]
    pub unsafe fn __Cr_dtor_51c89(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_RecursionGroup>>::__Cr_dtor_da15e(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_RecursionGroup>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_40cd5(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
    ) {
        __construct_at_function_fn_3265(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_cdf42(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_RecursionGroup>,
    ) {
        __construct_at_function_fn_1ca9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_abcb(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_930d2) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_40cd5(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_57ad(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_02ecb) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_cdf42(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_15532 {
    #[inline]
    pub unsafe fn __Cr_dtor_f7c57(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_SubType>>::__Cr_dtor_eb5ce(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_SubType>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_33a40(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_SubType>,
    ) {
        __construct_at_function_fn_58d0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_9e50d(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_SubType>,
    ) {
        __construct_at_function_fn_2b93(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_6346(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_25bed) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_33a40(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_bf3d(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_af260) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_9e50d(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __Cr___optional_storage_base_function_fn_4f020 {
    #[inline]
    pub unsafe fn __Cr_dtor_dbde6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_ValType>>::__Cr_dtor_b5f66(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_ValType>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_ref_function_fn_ref_163_54d83(
        this: *mut Self,
        __args: *const __Cr_function_703b7<*mut vector_vector_ValType>,
    ) {
        __construct_at_function_fn_5276(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_function_fn_function_fn_ref_163_8fe0d(
        this: *mut Self,
        __args: *mut __Cr_function_703b7<*mut vector_vector_ValType>,
    ) {
        __construct_at_function_fn_4ac2(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_e19a(this: *mut Self, __opt: *const __Cr___optional_copy_base_function_fn_0_9475f) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_ref_function_fn_ref_163_54d83(
                this,
                Self::__Cr___get_const_24041(__opt as *const Self),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_1ed9(this: *mut Self, __opt: *mut __Cr___optional_move_base_function_fn_0_5ce75) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_function_fn_function_fn_ref_163_8fe0d(
                this,
                Self::__Cr___get_7d6cb(__opt as *mut Self),
            );
        }
    }
}

impl __optional_storage_base_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, p2: *mut list_CopyableAny) {
        __Cr___optional_destruct_base_85709::<list_CopyableAny>::ctor_list_CopyableAny_ref(
            this as *mut __Cr___optional_destruct_base_85709<list_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ad616(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<list_CopyableAny>::__Cr_dtor_970d5(
            this as *mut __Cr___optional_destruct_base_85709<list_CopyableAny>,
        );
    }
}

impl __optional_storage_base_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_ElementOfImplCorpusType,
    ) {
        __Cr___optional_destruct_base_85709::<list_ElementOfImplCorpusType>::ctor_list_ElementOfImplCorpusType_ref(
            this as *mut __Cr___optional_destruct_base_85709<list_ElementOfImplCorpusType>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base_list_i32 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_i32_ref(this: *mut Self, p1: in_place_t, p2: *mut list_i32) {
        __Cr___optional_destruct_base_85709::<list_i32>::ctor_list_i32_ref(
            this as *mut __Cr___optional_destruct_base_85709<list_i32>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base_3141 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_6dd3_ref(this: *mut Self, p1: in_place_t, p2: *mut list_6dd3) {
        __Cr___optional_destruct_base_85709::<list_6dd3>::ctor_49a9(
            this as *mut __Cr___optional_destruct_base_85709<list_6dd3>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_af278(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<list_6dd3>::__Cr_dtor_38591(
            this as *mut __Cr___optional_destruct_base_85709<list_6dd3>,
        );
    }
}

impl __optional_storage_base_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_tuple_string_CopyableAny,
    ) {
        __Cr___optional_destruct_base_85709::<list_tuple_string_CopyableAny>::ctor_5099(
            this as *mut __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_19c59(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<list_tuple_string_CopyableAny>::__Cr_dtor_af688(
            this as *mut __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny>,
        );
    }
}

impl __optional_storage_base_e7a6 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_c7b7_ref(this: *mut Self, p1: in_place_t, p2: *mut list_c7b7) {
        __Cr___optional_destruct_base_85709::<list_c7b7>::ctor_dd84(
            this as *mut __Cr___optional_destruct_base_85709<list_c7b7>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0cae6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<list_c7b7>::__Cr_dtor_cbe1f(
            this as *mut __Cr___optional_destruct_base_85709<list_c7b7>,
        );
    }
}

impl __optional_storage_base_ac42 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_5fbf0(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __Cr___optional_destruct_base_85709::<list_24c3>::ctor_d383(
            this as *mut __Cr___optional_destruct_base_85709<list_24c3>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_67cc8(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __Cr___optional_destruct_base_85709::<list_24c3>::ctor_b516(
            this as *mut __Cr___optional_destruct_base_85709<list_24c3>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_21c7a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<list_24c3>::__Cr_dtor_9542d(
            this as *mut __Cr___optional_destruct_base_85709<list_24c3>,
        );
    }

    #[inline]
    pub unsafe fn __construct_aaf3(this: *mut Self, __args: *mut list_24c3) {
        __construct_at_de13(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_48e0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_dfd27(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_CopyableAny_7dda>::new_679f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_791da(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_CopyableAny_7dda>::new_a101(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_21c94(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_7dda>::__Cr_dtor_27e7f(
            this as *mut __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda>,
        );
    }

    #[inline]
    pub unsafe fn __construct_4235(this: *mut Self, __args: *mut tuple_CopyableAny_7dda) {
        __construct_at_52ee(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_de59 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_7f599(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_CopyableAny_aefe>::new_e894(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_ada70(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_CopyableAny_aefe>::new_2176(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7bfc(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_aefe>::__Cr_dtor_60717(
            this as *mut __Cr___optional_destruct_base_85709<tuple_CopyableAny_aefe>,
        );
    }

    #[inline]
    pub unsafe fn __construct_96f5(this: *mut Self, __args: *mut tuple_CopyableAny_aefe) {
        __construct_at_98df(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_f24cb(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_CopyableAny_CopyableAny>::new_cca2(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_ba072(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            base:
                __Cr___optional_destruct_base_85709::<tuple_CopyableAny_CopyableAny>::new_tuple_CopyableAny_CopyableAny(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_08edd(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_CopyableAny>::__Cr_dtor_19aaf(
            this as *mut __Cr___optional_destruct_base_85709<tuple_CopyableAny_CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn __construct_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        __construct_at_0886(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_4b60c(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<CopyableAny>>::new_tuple_CopyableAny(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_5eda1(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<CopyableAny>>::new_tuple_CopyableAny_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e4293(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_02b41(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<CopyableAny>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_tuple_CopyableAny(this: *mut Self, __args: *mut __Cr_tuple_39ed7<CopyableAny>) {
        __construct_at_5248(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_9c54 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_edad8(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_b38f>::new_295c(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_08b73(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_b38f>::new_d3e1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_07bb1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_b38f>::__Cr_dtor_01c71(
            this as *mut __Cr___optional_destruct_base_85709<tuple_b38f>,
        );
    }
}

impl __optional_storage_base_e273 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_e818e(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_1705>::new_8344(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_f3cd3(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_1705>::new_1315(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d203c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_1705>::__Cr_dtor_b5953(
            this as *mut __Cr___optional_destruct_base_85709<tuple_1705>,
        );
    }
}

impl __optional_storage_base_8259 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_ca816(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_c20e>::new_93f3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_96876(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_c20e>::new_5d18(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4279f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_c20e>::__Cr_dtor_e009d(
            this as *mut __Cr___optional_destruct_base_85709<tuple_c20e>,
        );
    }
}

impl __optional_storage_base_671f {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_34ed9(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_5abf>::new_f576(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_5f94e(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_5abf>::new_35b0(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_179ce(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_5abf>::__Cr_dtor_9a527(
            this as *mut __Cr___optional_destruct_base_85709<tuple_5abf>,
        );
    }
}

impl __optional_storage_base_fd9a {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_d4d47(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __Cr___optional_destruct_base_85709::<tuple_8723>::ctor_09b1(
            this as *mut __Cr___optional_destruct_base_85709<tuple_8723>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_280da(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __Cr___optional_destruct_base_85709::<tuple_8723>::ctor_c9ca(
            this as *mut __Cr___optional_destruct_base_85709<tuple_8723>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3f594(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_8723>::__Cr_dtor_b42ee(
            this as *mut __Cr___optional_destruct_base_85709<tuple_8723>,
        );
    }
}

impl __optional_storage_base_5af7 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_afb8e(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_292b>::new_305c(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_99d25(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_292b>::new_fd36(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c24ce(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_292b>::__Cr_dtor_9249c(
            this as *mut __Cr___optional_destruct_base_85709<tuple_292b>,
        );
    }
}

impl __optional_storage_base_3e12 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_8cbed(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_ASTNode_CopyableAny_CopyableAny>::ctor_b415(
            this as *mut __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_43c74(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_ASTNode_CopyableAny_CopyableAny>::ctor_c44e(
            this as *mut __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9e568(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_ASTNode_CopyableAny_CopyableAny>::__Cr_dtor_6674a(
            this as *mut __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
        );
    }
}

impl __optional_storage_base_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8_bool>::new_tuple_i32_i32_vector_u8_bool(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_b84cf(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8_bool>::__Cr_ctor_tuple_i32_i32_vector_u8_bool_ref_in_place_t_tuple_i32_i32_vector_u8_bool_ref_96_5a07c(this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_82877(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8_bool>::__Cr_ctor_tuple_i32_i32_vector_u8_bool_ref_in_place_t_tuple_i32_i32_vector_u8_bool_ref_96_43924(this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a042d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8_bool>::__Cr_dtor_4fae8(
            this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>,
        );
    }
}

impl __optional_storage_base_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_ref(p1: in_place_t, p2: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8>::new_tuple_i32_i32_vector_u8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_825b9(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8>::__Cr_ctor_tuple_i32_i32_vector_u8_ref_in_place_t_tuple_i32_i32_vector_u8_ref_96_6e24a(this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_bf75e(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8>::__Cr_ctor_tuple_i32_i32_vector_u8_ref_in_place_t_tuple_i32_i32_vector_u8_ref_96_e7a1a(this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a8234(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_i32_i32_vector_u8>::__Cr_dtor_f4a11(
            this as *mut __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>,
        );
    }
}

impl __optional_storage_base_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_CopyableAny>>::ctor_tuple_list_CopyableAny_ref(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6d756(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_CopyableAny>>::__Cr_dtor_106c4(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>>,
        );
    }
}

impl __optional_storage_base_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_bea90(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_list_i32_list_i32>::ctor_tuple_list_i32_list_i32(
            this as *mut __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_71827(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_list_i32_list_i32>::ctor_tuple_list_i32_list_i32_ref(
            this as *mut __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0a1cf(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_list_i32_list_i32>::__Cr_dtor_04f5b(
            this as *mut __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>,
        );
    }
}

impl __optional_storage_base_977b {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_ac464(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __Cr___optional_destruct_base_85709::<tuple_fff1>::ctor_b5cb(
            this as *mut __Cr___optional_destruct_base_85709<tuple_fff1>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_3ecca(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __Cr___optional_destruct_base_85709::<tuple_fff1>::ctor_db3a(
            this as *mut __Cr___optional_destruct_base_85709<tuple_fff1>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e197e(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_fff1>::__Cr_dtor_d0a79(
            this as *mut __Cr___optional_destruct_base_85709<tuple_fff1>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ca23(this: *mut Self, __args: *mut tuple_fff1) {
        __construct_at_8e0e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_99a1 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::ctor_758f(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f0ee4(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::__Cr_dtor_8cfd3(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
        );
    }
}

impl __optional_storage_base_a19d {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_3478b(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __Cr___optional_destruct_base_85709::<tuple_4b37>::ctor_7394(
            this as *mut __Cr___optional_destruct_base_85709<tuple_4b37>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_43eb2(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __Cr___optional_destruct_base_85709::<tuple_4b37>::ctor_c563(
            this as *mut __Cr___optional_destruct_base_85709<tuple_4b37>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_59b37(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_4b37>::__Cr_dtor_68986(
            this as *mut __Cr___optional_destruct_base_85709<tuple_4b37>,
        );
    }
}

impl __optional_storage_base_f747 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_2efa5(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __Cr___optional_destruct_base_85709::<tuple_7018>::ctor_0fd4(
            this as *mut __Cr___optional_destruct_base_85709<tuple_7018>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_c4bba(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __Cr___optional_destruct_base_85709::<tuple_7018>::ctor_0b9d(
            this as *mut __Cr___optional_destruct_base_85709<tuple_7018>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_60f9a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_7018>::__Cr_dtor_1118a(
            this as *mut __Cr___optional_destruct_base_85709<tuple_7018>,
        );
    }
}

impl __optional_storage_base_d215 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_c801>>::ctor_fb68(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4d78c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_c801>>::__Cr_dtor_56112(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>>,
        );
    }
}

impl __optional_storage_base_cf88 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_99c0c(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __Cr___optional_destruct_base_85709::<tuple_5bd2>::ctor_67c9(
            this as *mut __Cr___optional_destruct_base_85709<tuple_5bd2>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_d98a8(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __Cr___optional_destruct_base_85709::<tuple_5bd2>::ctor_4d80(
            this as *mut __Cr___optional_destruct_base_85709<tuple_5bd2>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_16662(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_5bd2>::__Cr_dtor_a7161(
            this as *mut __Cr___optional_destruct_base_85709<tuple_5bd2>,
        );
    }
}

impl __optional_storage_base_0aaf {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_756dd(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_24c3>>::ctor_258c(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_00388(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_24c3>>::ctor_d5a2(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06703(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<list_24c3>>::__Cr_dtor_280fa(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
        );
    }
}

impl __optional_storage_base_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_30315(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_string_CopyableAny>::ctor_tuple_string_CopyableAny_ref(
            this as *mut __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_6ec71(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_string_CopyableAny>::ctor_tuple_string_CopyableAny(
            this as *mut __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4c509(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_string_CopyableAny>::__Cr_dtor_87610(
            this as *mut __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>,
        );
    }
}

impl __optional_storage_base_tuple_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_d8b70(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_string_string,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_string_string>::__Cr_ctor_tuple_string_string_ref_in_place_t_tuple_string_string_ref_96_ab3cd(this as *mut __Cr___optional_destruct_base_85709<tuple_string_string>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_9373c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_string_string>::ctor_tuple_string_string(
            this as *mut __Cr___optional_destruct_base_85709<tuple_string_string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_f8e05(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_string_string>::__Cr_ctor_tuple_string_string_ref_in_place_t_tuple_string_string_ref_96_a7ea2(this as *mut __Cr___optional_destruct_base_85709<tuple_string_string>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6607(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_string_string>::__Cr_dtor_a2d36(
            this as *mut __Cr___optional_destruct_base_85709<tuple_string_string>,
        );
    }
}

impl __optional_storage_base_tuple_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_8b602(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_destruct_base_tuple_string_0::__Cr_ctor_tuple_string_ref_in_place_t_tuple_string_ref_96_82ddb(
            this as *mut __optional_destruct_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_6e787(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_destruct_base_tuple_string_0::ctor_tuple_string(
            this as *mut __optional_destruct_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_d1dea(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_destruct_base_tuple_string_0::__Cr_ctor_tuple_string_ref_in_place_t_tuple_string_ref_96_71c33(
            this as *mut __optional_destruct_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f265(this: *mut Self) {
        __optional_destruct_base_tuple_string_0::__Cr_dtor_80934(this as *mut __optional_destruct_base_tuple_string_0);
    }
}

impl __optional_storage_base_2626 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_2c263(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_8356>::new_d748(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_c3f68(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_8356>::new_8b54(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2b2f4(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_8356>::__Cr_dtor_f1ce9(
            this as *mut __Cr___optional_destruct_base_85709<tuple_8356>,
        );
    }
}

impl __optional_storage_base_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_23ae1(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_destruct_base_tuple_tuple_CopyableAny_0::new_tuple_tuple_CopyableAny_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_08bdf(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_destruct_base_tuple_tuple_CopyableAny_0::new_tuple_tuple_CopyableAny(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_41e6a(this: *mut Self) {
        __optional_destruct_base_tuple_tuple_CopyableAny_0::__Cr_dtor_34a32(
            this as *mut __optional_destruct_base_tuple_tuple_CopyableAny_0,
        );
    }
}

impl __optional_storage_base_1884 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_9658f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<tuple_fff1>>::ctor_af10(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_53113(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<tuple_fff1>>::ctor_c03f(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cb702(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<tuple_fff1>>::__Cr_dtor_5f06d(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
        );
    }
}

impl __optional_storage_base_5ded {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_88d39(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __Cr___optional_destruct_base_85709::<tuple_d73d>::ctor_497a(
            this as *mut __Cr___optional_destruct_base_85709<tuple_d73d>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_25347(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __Cr___optional_destruct_base_85709::<tuple_d73d>::ctor_1e46(
            this as *mut __Cr___optional_destruct_base_85709<tuple_d73d>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2eb6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_d73d>::__Cr_dtor_4266b(
            this as *mut __Cr___optional_destruct_base_85709<tuple_d73d>,
        );
    }
}

impl __optional_storage_base_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_vector_i32_i32_ref(p1: in_place_t, p2: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<tuple_vector_i32_i32>::new_tuple_vector_i32_i32(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_02484(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_vector_i32_i32,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_vector_i32_i32>::__Cr_ctor_tuple_vector_i32_i32_ref_in_place_t_tuple_vector_i32_i32_ref_96_344d2(this as *mut __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_9193a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_vector_i32_i32,
    ) {
        __Cr___optional_destruct_base_85709::<tuple_vector_i32_i32>::__Cr_ctor_tuple_vector_i32_i32_ref_in_place_t_tuple_vector_i32_i32_ref_96_a99ac(this as *mut __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_82a4a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<tuple_vector_i32_i32>::__Cr_dtor_b8d1c(
            this as *mut __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>,
        );
    }
}

impl __optional_storage_base_8018 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_b25f0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::ctor_2972(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4d1d5(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::ctor_104a(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_92c89(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::__Cr_dtor_d99c7(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>,
        );
    }

    #[inline]
    pub unsafe fn __construct_9c59(this: *mut Self, __args: in_place_index_t<0>, __args_2: *mut CopyableAny) {
        __construct_at_8895(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_a321(this: *mut Self, __args: in_place_index_t<1>, __args_2: *mut CopyableAny) {
        __construct_at_01e1(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_122a(this: *mut Self, __args: in_place_index_t<2>, __args_2: *mut CopyableAny) {
        __construct_at_f7b6(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_8715(this: *mut Self, __args: in_place_index_t<3>, __args_2: *mut CopyableAny) {
        __construct_at_5fe0(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_0265 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_a786b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::ctor_5f5d(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_d0731(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::ctor_29f2(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b84a2(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::__Cr_dtor_08804(
            this as *mut __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>,
        );
    }

    #[inline]
    pub unsafe fn __construct_758a(this: *mut Self, __args: in_place_index_t<0>, __args_2: *mut CopyableAny) {
        __construct_at_adde(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_1d94(
        this: *mut Self,
        __args: in_place_index_t<1>,
        __args_2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __construct_at_c12b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_a326(
        this: *mut Self,
        __args: in_place_index_t<2>,
        __args_2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __construct_at_40d9(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_2588 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_cef67(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::ctor_1a62(
            this as *mut __Cr___optional_destruct_base_85709<variant_d3fa>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_043ef(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::ctor_1f59(
            this as *mut __Cr___optional_destruct_base_85709<variant_d3fa>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_be3c9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::__Cr_dtor_aea2e(
            this as *mut __Cr___optional_destruct_base_85709<variant_d3fa>,
        );
    }
}

impl __optional_storage_base_58c0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_f366a(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::ctor_085e(
            this as *mut __Cr___optional_destruct_base_85709<variant_e1d0>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_70dd3(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::ctor_738e(
            this as *mut __Cr___optional_destruct_base_85709<variant_e1d0>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3e223(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::__Cr_dtor_53916(
            this as *mut __Cr___optional_destruct_base_85709<variant_e1d0>,
        );
    }
}

impl __optional_storage_base_d835 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_2221d(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __Cr___optional_destruct_base_85709::<variant_00fe>::ctor_2ac8(
            this as *mut __Cr___optional_destruct_base_85709<variant_00fe>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_e49eb(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __Cr___optional_destruct_base_85709::<variant_00fe>::ctor_28c1(
            this as *mut __Cr___optional_destruct_base_85709<variant_00fe>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4459c(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_00fe>::__Cr_dtor_cfd31(
            this as *mut __Cr___optional_destruct_base_85709<variant_00fe>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_0411 {
    pub base: __Cr___optional_destruct_base_85709<variant_37e9>,
}

impl __optional_storage_base_0411 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_945ed(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __Cr___optional_destruct_base_85709::<variant_37e9>::ctor_6e2f(
            this as *mut __Cr___optional_destruct_base_85709<variant_37e9>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_ee26a(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __Cr___optional_destruct_base_85709::<variant_37e9>::ctor_7c4d(
            this as *mut __Cr___optional_destruct_base_85709<variant_37e9>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __Cr___optional_destruct_base_85709::<variant_37e9>::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<variant_37e9>::__Cr_dtor_e3161(
            this as *mut __Cr___optional_destruct_base_85709<variant_37e9>,
        );
    }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }

    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut variant_37e9 { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __construct_b918(this: *mut Self, __args: in_place_index_t<0>, __args_2: *mut tuple_7018) {
        __construct_at_aeba(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_547d(this: *mut Self, __args: in_place_index_t<1>, __args_2: *mut tuple_7018) {
        __construct_at_e614(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_vector_string {
    #[inline]
    pub unsafe fn __Cr_dtor_2b76f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<vector_string>::__Cr_dtor_fdf29(
            this as *mut __Cr___optional_destruct_base_85709<vector_string>,
        );
    }
}

impl __optional_storage_base_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_40c8a(this: *mut Self, p1: in_place_t, p2: *const vector_JsType) {
        __Cr___optional_destruct_base_85709::<vector_JsType>::__Cr_ctor_vector_u8_ref_in_place_t_vector_u8_ref_96_9f1e6(
            this as *mut __Cr___optional_destruct_base_85709<vector_JsType>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_3f9fb(this: *mut Self, p1: in_place_t, p2: *mut vector_JsType) {
        __Cr___optional_destruct_base_85709::<vector_JsType>::__Cr_ctor_vector_u8_ref_in_place_t_vector_u8_ref_96_7d9aa(
            this as *mut __Cr___optional_destruct_base_85709<vector_JsType>,
            p1,
            p2,
        );
    }
}

impl __optional_storage_base_IsolateWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_73bb2(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<IsolateWrapper>::__Cr_dtor_8cd3e(
            this as *mut __Cr___optional_destruct_base_85709<IsolateWrapper>,
        );
    }

    #[inline]
    pub unsafe fn __construct_CountersMode(this: *mut Self, __args: CountersMode) {
        __construct_at_IsolateWrapper_f099(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_1bf30(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CppGCManaged_Ptr<NativeModule>>::__Cr_dtor_8520d(
            this as *mut __Cr___optional_destruct_base_85709<CppGCManaged_Ptr<NativeModule>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Ptr(this: *mut Self, __args: *mut CppGCManaged_Ptr<NativeModule>) {
        __construct_at_Ptr_Ptr_Ptr_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_HandleScope {
    #[inline]
    pub unsafe fn __Cr_dtor_5567d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<HandleScope>::__Cr_dtor_1d75e(
            this as *mut __Cr___optional_destruct_base_85709<HandleScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_99828(this: *mut Self, __args: *mut Isolate) {
        __construct_at_HandleScope_a21f(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_PersistentHandlesScope {
    #[inline]
    pub unsafe fn __Cr_dtor_5af12(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<PersistentHandlesScope>::__Cr_dtor_700ba(
            this as *mut __Cr___optional_destruct_base_85709<PersistentHandlesScope>,
        );
    }
}

impl __optional_storage_base_ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_25dac(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ZoneVector<CopyAssignable>>::__Cr_dtor_37f42(
            this as *mut __Cr___optional_destruct_base_85709<ZoneVector<CopyAssignable>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_b709(this: *mut Self, __args: initializer_list<CopyAssignable>, __args_2: *mut Zone) {
        __construct_at_3e66(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_43f00(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ZoneVector<MoveAssignable>>::__Cr_dtor_e48dc(
            this as *mut __Cr___optional_destruct_base_85709<ZoneVector<MoveAssignable>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_8629(this: *mut Self, __args: initializer_list<MoveAssignable>, __args_2: *mut Zone) {
        __construct_at_6b4f(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_75618(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ZoneVector<NotAssignable>>::__Cr_dtor_6b632(
            this as *mut __Cr___optional_destruct_base_85709<ZoneVector<NotAssignable>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_88d8(this: *mut Self, __args: initializer_list<NotAssignable>, __args_2: *mut Zone) {
        __construct_at_59ab(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_bdab {
    #[inline]
    pub unsafe fn __Cr_dtor_1dc5f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_edd0>>::__Cr_dtor_4c68e(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_edd0>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_890b(this: *mut Self, __args: *mut Assembler_GraphVisitor_edd0, __args_2: *mut Block) {
        __construct_at_b6a1(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_c970 {
    #[inline]
    pub unsafe fn __Cr_dtor_1ad2d(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_d67f>>::__Cr_dtor_fe646(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d67f>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_480a(this: *mut Self, __args: *mut Assembler_GraphVisitor_d67f, __args_2: *mut Block) {
        __construct_at_cf6e(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_5eee {
    #[inline]
    pub unsafe fn __Cr_dtor_ec726(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_1320>>::__Cr_dtor_595e0(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1320>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_d5f6(this: *mut Self, __args: *mut Assembler_GraphVisitor_1320, __args_2: *mut Block) {
        __construct_at_89f2(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_2c9d {
    #[inline]
    pub unsafe fn __Cr_dtor_8efb9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>::__Cr_dtor_e5ecf(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_441c(this: *mut Self, __args: *mut Assembler_GraphVisitor_7f3a, __args_2: *mut Block) {
        __construct_at_0a15(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_bb49 {
    #[inline]
    pub unsafe fn __Cr_dtor_491f6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_f472>>::__Cr_dtor_6a792(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f472>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ff9d(this: *mut Self, __args: *mut Assembler_GraphVisitor_f472, __args_2: *mut Block) {
        __construct_at_c1ff(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_a543 {
    #[inline]
    pub unsafe fn __Cr_dtor_9afd0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_accf>>::__Cr_dtor_ad6b0(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_accf>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_5593(this: *mut Self, __args: *mut Assembler_GraphVisitor_accf, __args_2: *mut Block) {
        __construct_at_b64b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_94cd {
    #[inline]
    pub unsafe fn __Cr_dtor_fa0d8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_fe30>>::__Cr_dtor_606f6(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_fe30>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_c6c2(this: *mut Self, __args: *mut Assembler_GraphVisitor_fe30, __args_2: *mut Block) {
        __construct_at_520f(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_cb9a {
    #[inline]
    pub unsafe fn __Cr_dtor_54d87(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>::__Cr_dtor_7f465(this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>);
    }

    #[inline]
    pub unsafe fn __construct_b50f(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_LoopPeelingReducer,
        __args_2: *mut Block,
    ) {
        __construct_at_7318(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_f2ae {
    #[inline]
    pub unsafe fn __Cr_dtor_97cd3(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_04bb>>::__Cr_dtor_e1583(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_04bb>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_4f1e(this: *mut Self, __args: *mut Assembler_GraphVisitor_04bb, __args_2: *mut Block) {
        __construct_at_7fc3(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_5e5a {
    #[inline]
    pub unsafe fn __Cr_dtor_03c31(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_01e4>>::__Cr_dtor_0d720(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_01e4>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_c37c(this: *mut Self, __args: *mut Assembler_GraphVisitor_01e4, __args_2: *mut Block) {
        __construct_at_e467(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_9025 {
    #[inline]
    pub unsafe fn __Cr_dtor_927c6(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_4f84>>::__Cr_dtor_a780c(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_4f84>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_64bb(this: *mut Self, __args: *mut Assembler_GraphVisitor_4f84, __args_2: *mut Block) {
        __construct_at_4bd4(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_4445 {
    #[inline]
    pub unsafe fn __Cr_dtor_39c2f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_79d5>>::__Cr_dtor_6ad01(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_79d5>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_9372(this: *mut Self, __args: *mut Assembler_GraphVisitor_79d5, __args_2: *mut Block) {
        __construct_at_5890(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_08e8 {
    #[inline]
    pub unsafe fn __Cr_dtor_8dc8f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>::__Cr_dtor_8c1ed(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_ce48(this: *mut Self, __args: *mut Assembler_GraphVisitor_f4d1, __args_2: *mut Block) {
        __construct_at_eb5c(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_8493 {
    #[inline]
    pub unsafe fn __Cr_dtor_0b58b(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_d259>>::__Cr_dtor_e8604(
            this as *mut __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d259>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_c9d8(this: *mut Self, __args: *mut Assembler_GraphVisitor_d259, __args_2: *mut Block) {
        __construct_at_19cc(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_CodeSpaceWriteScope {
    #[inline]
    pub unsafe fn __Cr_dtor_53372(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<CodeSpaceWriteScope>::__Cr_dtor_a1201(
            this as *mut __Cr___optional_destruct_base_85709<CodeSpaceWriteScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_163_00994(this: *mut Self) {
        __construct_at_96ca(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn __construct_DictionaryEntry_vector_u8_ref(
        this: *mut Self,
        __args: *const DictionaryEntry<vector_JsType>,
    ) {
        __construct_at_b1fe(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from_266e(
        this: *mut Self,
        __opt: *const __optional_copy_base_DictionaryEntry_vector_u8_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_DictionaryEntry_vector_u8_ref(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }
}

impl __optional_storage_base_ThreadStackInfo {
    #[inline]
    pub unsafe fn __Cr___construct_163_cff29(this: *mut Self) {
        __construct_at_ThreadStackInfo_24dd(&raw mut (*this).base.__val_);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_storage_base_Type_ba89e {
    #[inline]
    pub unsafe fn __construct_usize_ref(this: *mut Self, __args: usize) {
        __construct_at_i32_usize_ref_i32_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___construct_i8_array_ref_i8_array_ref_163_ec6fe(this: *mut Self, __args: *const [i8; 12]) {
        __construct_at_string_ptr_i8_array_ref_43::<12>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __assign_from_f4fa(this: *mut Self, __opt: *const __optional_copy_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(&raw const (*__opt).base.base.base) {
            if (*this).base.__engaged_ {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_const_24041(&raw const (*__opt).base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<basic_string<i8>>::__Cr_reset_7b03d(
                this as *mut __Cr___optional_destruct_base_85709<basic_string<i8>>,
            );
        } else {
            Self::__Cr___construct_string_ref_string_ref_163_bf46c(
                this,
                Self::__Cr___get_const_24041(&raw const (*__opt).base.base.base),
            );
        }
    }
}

impl __optional_storage_base_string_view {
    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_8a7d1(this: *mut Self, __args: *const basic_string<i8>) {
        __construct_at_string_view_0e96(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_f9ff {
    #[inline]
    pub unsafe fn __construct_in_place_index_t_0_ref_i8(this: *mut Self, __args: in_place_index_t<0>, __args_2: i8) {
        __construct_at_2305(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_0629(this: *mut Self, __args: in_place_index_t<1>, __args_2: ElementOfImplCorpusType) {
        __construct_at_e731(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_624d {
    #[inline]
    pub unsafe fn __construct_75a3(this: *mut Self, __args: in_place_index_t<0>, __args_2: ElementOfImplCorpusType) {
        __construct_at_5c3e(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_e1f1(this: *mut Self, __args: in_place_index_t<1>, __args_2: ElementOfImplCorpusType) {
        __construct_at_8ce7(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_9e09(this: *mut Self, __args: in_place_index_t<2>, __args_2: *mut tuple_cefd) {
        __construct_at_0c1d(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_5d93 {
    #[inline]
    pub unsafe fn __construct_2015(
        this: *mut Self,
        __args: in_place_index_t<0>,
        __args_2: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) {
        __construct_at_0411(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_e886(
        this: *mut Self,
        __args: in_place_index_t<1>,
        __args_2: __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) {
        __construct_at_d750(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Handle_Object {
    #[inline]
    pub unsafe fn __construct_Handle_String_(this: *mut Self, __args: Handle<String_>) {
        __construct_at_Handle_Object_e62a(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ZoneVector_Trivial {
    #[inline]
    pub unsafe fn __construct_b5c9(this: *mut Self, __args: initializer_list<Trivial>, __args_2: *mut Zone) {
        __construct_at_35db(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SourceFileMap {
    #[inline]
    pub unsafe fn __Cr___construct_SourceFileMap_ref_SourceFileMap_ref_163_7f273(
        this: *mut Self,
        __args: *mut SourceFileMap,
    ) {
        __construct_at_SourceFileMap_f8f0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_copy_base_def05<Span<IRObject>> {
    #[inline]
    pub unsafe fn new_in_place_t_vector_IRObject_ref(p1: in_place_t, p2: *const vector_IRObject) -> Self {
        Self { base: __optional_storage_base_Span_const_IRObject::new_in_place_t_vector_IRObject_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<bool> {
    #[inline]
    pub unsafe fn new_in_place_t___bit_reference_vector_bool_1_ref(
        p1: in_place_t,
        p2: __bit_reference<vector_bool>,
    ) -> Self {
        Self { base: __optional_storage_base_bool::new_in_place_t___bit_reference_vector_bool_1_ref(p1, p2) }
    }
}

impl __optional_copy_base_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_5267f(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_storage_base_CopyableAny::__Cr_new_in_place_t_CopyableAny_ref_a19f7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_cdc8d(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_storage_base_CopyableAny::__Cr_new_in_place_t_CopyableAny_ref_03ac4(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ac393(this: *mut Self) {
        __optional_storage_base_CopyableAny::__Cr_dtor_2f6e7(this as *mut __optional_storage_base_CopyableAny);
    }
}

impl __optional_copy_base_DictionaryEntry_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_DictionaryEntry_string_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __optional_storage_base_DictionaryEntry_string::ctor_in_place_t_DictionaryEntry_string_ref(
            this as *mut __optional_storage_base_DictionaryEntry_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2a606(this: *mut Self) {
        __optional_storage_base_DictionaryEntry_string::__Cr_dtor_c7c7f(
            this as *mut __optional_storage_base_DictionaryEntry_string,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_base_DictionaryEntry_string_0_ref(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_DictionaryEntry_string::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_DictionaryEntry_string, base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_DictionaryEntry_string::__construct_from_13fa(
            this as *mut __optional_storage_base_DictionaryEntry_string,
            __opt,
        );
    }
}

impl __optional_copy_base_Input_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_2e7d3(this: *mut Self) {
        __optional_storage_base_Input::__Cr_dtor_07e2c(this as *mut __optional_storage_base_Input);
    }
}

impl __optional_copy_base_ASTNode_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_34f62(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_storage_base_ASTNode::__Cr_ctor_in_place_t_ASTNode_ref_8fb7d(
            this as *mut __optional_storage_base_ASTNode,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_3fc9f(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_storage_base_ASTNode::__Cr_ctor_in_place_t_ASTNode_ref_617b9(
            this as *mut __optional_storage_base_ASTNode,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7a088(this: *mut Self) {
        __optional_storage_base_ASTNode::__Cr_dtor_ad26c(this as *mut __optional_storage_base_ASTNode);
    }
}

impl __optional_copy_base_IRObject_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_IRObject_ref(this: *mut Self, p1: in_place_t, p2: *mut IRObject) {
        __optional_storage_base_IRObject::ctor_in_place_t_IRObject_ref(
            this as *mut __optional_storage_base_IRObject,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_caa84(this: *mut Self) {
        __optional_storage_base_IRObject::__Cr_dtor_a88f7(this as *mut __optional_storage_base_IRObject);
    }
}

impl __Cr___optional_copy_base_function_fn_0_98950 {
    #[inline]
    pub unsafe fn __Cr_dtor_75fe8(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_e6a00::__Cr_dtor_11666(
            this as *mut __Cr___optional_storage_base_function_fn_e6a00,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_9f7df(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_e6a00::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_e6a00, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_e6a00::__construct_from_5259(
            this as *mut __Cr___optional_storage_base_function_fn_e6a00,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_ed126 {
    #[inline]
    pub unsafe fn __Cr_dtor_1ca91(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_5697c::__Cr_dtor_aebff(
            this as *mut __Cr___optional_storage_base_function_fn_5697c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_51dc1(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_5697c::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_5697c, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_5697c::__construct_from_4a44(
            this as *mut __Cr___optional_storage_base_function_fn_5697c,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_333c5 {
    #[inline]
    pub unsafe fn __Cr_dtor_4f15a(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_3a3a3::__Cr_dtor_1fe56(
            this as *mut __Cr___optional_storage_base_function_fn_3a3a3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_3473a(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_3a3a3::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_3a3a3, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_3a3a3::__construct_from_5c4e(
            this as *mut __Cr___optional_storage_base_function_fn_3a3a3,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_4626c {
    #[inline]
    pub unsafe fn __Cr_dtor_e4e30(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_21f0c::__Cr_dtor_2ea46(
            this as *mut __Cr___optional_storage_base_function_fn_21f0c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_46119(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_21f0c::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_21f0c, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_21f0c::__construct_from_3a11(
            this as *mut __Cr___optional_storage_base_function_fn_21f0c,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_fdce0 {
    #[inline]
    pub unsafe fn __Cr_dtor_d8a62(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_f2428::__Cr_dtor_60d6c(
            this as *mut __Cr___optional_storage_base_function_fn_f2428,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_85eb4(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_f2428::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_f2428, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_f2428::__construct_from_6708(
            this as *mut __Cr___optional_storage_base_function_fn_f2428,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_158eb {
    #[inline]
    pub unsafe fn __Cr_dtor_8ea47(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_ffc03::__Cr_dtor_c794a(
            this as *mut __Cr___optional_storage_base_function_fn_ffc03,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_668e0(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_ffc03::__Cr_dtor_b66ba(
            this as *mut __Cr___optional_storage_base_function_fn_ffc03,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_50c40(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_ffc03::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_ffc03, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ffc03::__construct_from_c4ab(
            this as *mut __Cr___optional_storage_base_function_fn_ffc03,
            __opt,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_dab3e(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_ffc03::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_ffc03, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ffc03::__construct_from_ce7d(
            this as *mut __Cr___optional_storage_base_function_fn_ffc03,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_e64a1 {
    #[inline]
    pub unsafe fn __Cr_dtor_39cd0(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_eb569::__Cr_dtor_f9ca1(
            this as *mut __Cr___optional_storage_base_function_fn_eb569,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_84370(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_eb569::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_eb569, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_eb569::__construct_from_1666(
            this as *mut __Cr___optional_storage_base_function_fn_eb569,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_c2227 {
    #[inline]
    pub unsafe fn __Cr_dtor_72856(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_d8adc::__Cr_dtor_8f98e(
            this as *mut __Cr___optional_storage_base_function_fn_d8adc,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_4d83b(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_d8adc::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_d8adc, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_d8adc::__construct_from_0495(
            this as *mut __Cr___optional_storage_base_function_fn_d8adc,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_2f09f {
    #[inline]
    pub unsafe fn __Cr_dtor_897c5(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_7f817::__Cr_dtor_bc0c7(
            this as *mut __Cr___optional_storage_base_function_fn_7f817,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_1a369(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_7f817::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_7f817, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7f817::__construct_from_9da1(
            this as *mut __Cr___optional_storage_base_function_fn_7f817,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_4c10d {
    #[inline]
    pub unsafe fn __Cr_dtor_36a63(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_09bb6::__Cr_dtor_55124(
            this as *mut __Cr___optional_storage_base_function_fn_09bb6,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_9dcca(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_09bb6::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_09bb6, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_09bb6::__construct_from_b547(
            this as *mut __Cr___optional_storage_base_function_fn_09bb6,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_93c9a {
    #[inline]
    pub unsafe fn __Cr_dtor_ad432(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_7e4cb::__Cr_dtor_408c2(
            this as *mut __Cr___optional_storage_base_function_fn_7e4cb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_e20b1(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_7e4cb::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_7e4cb, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7e4cb::__construct_from_e225(
            this as *mut __Cr___optional_storage_base_function_fn_7e4cb,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_929c3 {
    #[inline]
    pub unsafe fn __Cr_dtor_398d9(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_7d85a::__Cr_dtor_b7d43(
            this as *mut __Cr___optional_storage_base_function_fn_7d85a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_20217(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_7d85a::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_7d85a, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7d85a::__construct_from_40f1(
            this as *mut __Cr___optional_storage_base_function_fn_7d85a,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_bc7b8 {
    #[inline]
    pub unsafe fn __Cr_dtor_333bc(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_ac99f::__Cr_dtor_e9d25(
            this as *mut __Cr___optional_storage_base_function_fn_ac99f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_739b9(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_ac99f::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_ac99f, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ac99f::__construct_from_864e(
            this as *mut __Cr___optional_storage_base_function_fn_ac99f,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_6a44d {
    #[inline]
    pub unsafe fn __Cr_dtor_88279(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_1fc40::__Cr_dtor_91dd9(
            this as *mut __Cr___optional_storage_base_function_fn_1fc40,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_2955b(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_1fc40::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_1fc40, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_1fc40::__construct_from_3e8d(
            this as *mut __Cr___optional_storage_base_function_fn_1fc40,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_930d2 {
    #[inline]
    pub unsafe fn __Cr_dtor_368cd(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_f4eef::__Cr_dtor_51c89(
            this as *mut __Cr___optional_storage_base_function_fn_f4eef,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_dce60(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_f4eef::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_f4eef, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_f4eef::__construct_from_abcb(
            this as *mut __Cr___optional_storage_base_function_fn_f4eef,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_25bed {
    #[inline]
    pub unsafe fn __Cr_dtor_0e9d3(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_15532::__Cr_dtor_f7c57(
            this as *mut __Cr___optional_storage_base_function_fn_15532,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_99d0e(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_15532::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_15532, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_15532::__construct_from_6346(
            this as *mut __Cr___optional_storage_base_function_fn_15532,
            __opt,
        );
    }
}

impl __Cr___optional_copy_base_function_fn_0_9475f {
    #[inline]
    pub unsafe fn __Cr_dtor_e21ed(this: *mut Self) {
        __Cr___optional_storage_base_function_fn_4f020::__Cr_dtor_dbde6(
            this as *mut __Cr___optional_storage_base_function_fn_4f020,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_base_function_fn_0_ref_49671(this: *mut Self, __opt: *const Self) {
        let made_1 = __Cr___optional_storage_base_function_fn_4f020::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_storage_base_function_fn_4f020, base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_4f020::__construct_from_e19a(
            this as *mut __Cr___optional_storage_base_function_fn_4f020,
            __opt,
        );
    }
}

impl __optional_copy_base_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, p2: *mut list_CopyableAny) {
        __optional_storage_base_list_CopyableAny::ctor_in_place_t_list_CopyableAny_ref(
            this as *mut __optional_storage_base_list_CopyableAny,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_51db7(this: *mut Self) {
        __optional_storage_base_list_CopyableAny::__Cr_dtor_ad616(
            this as *mut __optional_storage_base_list_CopyableAny,
        );
    }
}

impl __optional_copy_base_list_ElementOfImplCorpusType_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_ElementOfImplCorpusType,
    ) {
        __optional_storage_base_list_ElementOfImplCorpusType::ctor_in_place_t_list_ElementOfImplCorpusType_ref(
            this as *mut __optional_storage_base_list_ElementOfImplCorpusType,
            p1,
            p2,
        );
    }
}

impl __optional_copy_base_list_i32_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_i32_ref(this: *mut Self, p1: in_place_t, p2: *mut list_i32) {
        __optional_storage_base_list_i32::ctor_in_place_t_list_i32_ref(
            this as *mut __optional_storage_base_list_i32,
            p1,
            p2,
        );
    }
}

impl __optional_copy_base_6437 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_6dd3_ref(this: *mut Self, p1: in_place_t, p2: *mut list_6dd3) {
        __optional_storage_base_3141::ctor_in_place_t_list_6dd3_ref(this as *mut __optional_storage_base_3141, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2b3bf(this: *mut Self) {
        __optional_storage_base_3141::__Cr_dtor_af278(this as *mut __optional_storage_base_3141);
    }
}

impl __optional_copy_base_list_tuple_string_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_tuple_string_CopyableAny,
    ) {
        __optional_storage_base_list_tuple_string_CopyableAny::ctor_in_place_t_list_tuple_string_CopyableAny_ref(
            this as *mut __optional_storage_base_list_tuple_string_CopyableAny,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d0c0(this: *mut Self) {
        __optional_storage_base_list_tuple_string_CopyableAny::__Cr_dtor_19c59(
            this as *mut __optional_storage_base_list_tuple_string_CopyableAny,
        );
    }
}

impl __optional_copy_base_f52b {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_c7b7_ref(this: *mut Self, p1: in_place_t, p2: *mut list_c7b7) {
        __optional_storage_base_e7a6::ctor_in_place_t_list_c7b7_ref(this as *mut __optional_storage_base_e7a6, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_60bf9(this: *mut Self) {
        __optional_storage_base_e7a6::__Cr_dtor_0cae6(this as *mut __optional_storage_base_e7a6);
    }
}

impl __optional_copy_base_60df {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_495f6(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_storage_base_ac42::__Cr_ctor_in_place_t_list_24c3_ref_5fbf0(
            this as *mut __optional_storage_base_ac42,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_90163(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_storage_base_ac42::__Cr_ctor_in_place_t_list_24c3_ref_67cc8(
            this as *mut __optional_storage_base_ac42,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d89ac(this: *mut Self) {
        __optional_storage_base_ac42::__Cr_dtor_21c7a(this as *mut __optional_storage_base_ac42);
    }
}

impl __optional_copy_base_11c0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_b7061(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_storage_base_48e0::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_791da(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_a09ee(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_storage_base_48e0::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_dfd27(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ca76b(this: *mut Self) {
        __optional_storage_base_48e0::__Cr_dtor_21c94(this as *mut __optional_storage_base_48e0);
    }
}

impl __optional_copy_base_2377 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_90a98(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_storage_base_de59::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_ada70(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_eb0a4(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_storage_base_de59::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_7f599(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a3113(this: *mut Self) {
        __optional_storage_base_de59::__Cr_dtor_c7bfc(this as *mut __optional_storage_base_de59);
    }
}

impl __optional_copy_base_tuple_CopyableAny_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_96fdc(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_storage_base_tuple_CopyableAny_CopyableAny::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_f24cb(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_e89a6(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_storage_base_tuple_CopyableAny_CopyableAny::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_ba072(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f29a(this: *mut Self) {
        __optional_storage_base_tuple_CopyableAny_CopyableAny::__Cr_dtor_08edd(
            this as *mut __optional_storage_base_tuple_CopyableAny_CopyableAny,
        );
    }
}

impl __optional_copy_base_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_9fca5(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_storage_base_tuple_CopyableAny::__Cr_new_in_place_t_tuple_CopyableAny_ref_5eda1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_24e0e(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_storage_base_tuple_CopyableAny::__Cr_new_in_place_t_tuple_CopyableAny_ref_4b60c(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_86057(this: *mut Self) {
        __optional_storage_base_tuple_CopyableAny::__Cr_dtor_e4293(
            this as *mut __optional_storage_base_tuple_CopyableAny,
        );
    }
}

impl __optional_copy_base_1235 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_03baf(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_storage_base_9c54::__Cr_new_in_place_t_tuple_b38f_ref_edad8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_af886(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_storage_base_9c54::__Cr_new_in_place_t_tuple_b38f_ref_08b73(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c893e(this: *mut Self) {
        __optional_storage_base_9c54::__Cr_dtor_07bb1(this as *mut __optional_storage_base_9c54);
    }
}

impl __optional_copy_base_96f0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_d2d22(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_storage_base_e273::__Cr_new_in_place_t_tuple_1705_ref_e818e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_f1326(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_storage_base_e273::__Cr_new_in_place_t_tuple_1705_ref_f3cd3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_af1c4(this: *mut Self) {
        __optional_storage_base_e273::__Cr_dtor_d203c(this as *mut __optional_storage_base_e273);
    }
}

impl __optional_copy_base_058c {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_af186(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_storage_base_8259::__Cr_new_in_place_t_tuple_c20e_ref_ca816(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_14b89(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_storage_base_8259::__Cr_new_in_place_t_tuple_c20e_ref_96876(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2975b(this: *mut Self) {
        __optional_storage_base_8259::__Cr_dtor_4279f(this as *mut __optional_storage_base_8259);
    }
}

impl __optional_copy_base_e344 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_64104(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_storage_base_671f::__Cr_new_in_place_t_tuple_5abf_ref_34ed9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_f1915(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_storage_base_671f::__Cr_new_in_place_t_tuple_5abf_ref_5f94e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eea60(this: *mut Self) {
        __optional_storage_base_671f::__Cr_dtor_179ce(this as *mut __optional_storage_base_671f);
    }
}

impl __optional_copy_base_d8a0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_fa3b0(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_storage_base_fd9a::__Cr_ctor_in_place_t_tuple_8723_ref_280da(
            this as *mut __optional_storage_base_fd9a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_171e0(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_storage_base_fd9a::__Cr_ctor_in_place_t_tuple_8723_ref_d4d47(
            this as *mut __optional_storage_base_fd9a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c72c3(this: *mut Self) {
        __optional_storage_base_fd9a::__Cr_dtor_3f594(this as *mut __optional_storage_base_fd9a);
    }
}

impl __optional_copy_base_9b7d {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_b238d(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_storage_base_5af7::__Cr_new_in_place_t_tuple_292b_ref_99d25(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_c9d31(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_storage_base_5af7::__Cr_new_in_place_t_tuple_292b_ref_afb8e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ff799(this: *mut Self) {
        __optional_storage_base_5af7::__Cr_dtor_c24ce(this as *mut __optional_storage_base_5af7);
    }
}

impl __optional_copy_base_7656 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_99a39(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_storage_base_3e12::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_8cbed(
            this as *mut __optional_storage_base_3e12,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_c64bd(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_storage_base_3e12::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_43c74(
            this as *mut __optional_storage_base_3e12,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_11079(this: *mut Self) {
        __optional_storage_base_3e12::__Cr_dtor_9e568(this as *mut __optional_storage_base_3e12);
    }
}

impl __optional_copy_base_tuple_i32_i32_vector_u8_bool_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: __optional_storage_base_tuple_i32_i32_vector_u8_bool::new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_39c09(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_storage_base_tuple_i32_i32_vector_u8_bool::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_b84cf(this as *mut __optional_storage_base_tuple_i32_i32_vector_u8_bool, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_ee43c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_storage_base_tuple_i32_i32_vector_u8_bool::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_82877(this as *mut __optional_storage_base_tuple_i32_i32_vector_u8_bool, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6574d(this: *mut Self) {
        __optional_storage_base_tuple_i32_i32_vector_u8_bool::__Cr_dtor_a042d(
            this as *mut __optional_storage_base_tuple_i32_i32_vector_u8_bool,
        );
    }
}

impl __optional_copy_base_tuple_i32_i32_vector_u8_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_ref(p1: in_place_t, p2: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __optional_storage_base_tuple_i32_i32_vector_u8::new_in_place_t_tuple_i32_i32_vector_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_2d74a(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8,
    ) {
        __optional_storage_base_tuple_i32_i32_vector_u8::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_825b9(
            this as *mut __optional_storage_base_tuple_i32_i32_vector_u8,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_cc411(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8,
    ) {
        __optional_storage_base_tuple_i32_i32_vector_u8::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_bf75e(
            this as *mut __optional_storage_base_tuple_i32_i32_vector_u8,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2fc53(this: *mut Self) {
        __optional_storage_base_tuple_i32_i32_vector_u8::__Cr_dtor_a8234(
            this as *mut __optional_storage_base_tuple_i32_i32_vector_u8,
        );
    }
}

impl __optional_copy_base_tuple_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __optional_storage_base_tuple_list_CopyableAny::ctor_in_place_t_tuple_list_CopyableAny_ref(
            this as *mut __optional_storage_base_tuple_list_CopyableAny,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_76a60(this: *mut Self) {
        __optional_storage_base_tuple_list_CopyableAny::__Cr_dtor_6d756(
            this as *mut __optional_storage_base_tuple_list_CopyableAny,
        );
    }
}

impl __optional_copy_base_tuple_list_i32_list_i32_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_d6691(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_storage_base_tuple_list_i32_list_i32::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_71827(
            this as *mut __optional_storage_base_tuple_list_i32_list_i32,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_a81d3(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_storage_base_tuple_list_i32_list_i32::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_bea90(
            this as *mut __optional_storage_base_tuple_list_i32_list_i32,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cfdec(this: *mut Self) {
        __optional_storage_base_tuple_list_i32_list_i32::__Cr_dtor_0a1cf(
            this as *mut __optional_storage_base_tuple_list_i32_list_i32,
        );
    }
}

impl __optional_copy_base_0b8a {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_b96eb(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_storage_base_977b::__Cr_ctor_in_place_t_tuple_fff1_ref_ac464(
            this as *mut __optional_storage_base_977b,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_1b561(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_storage_base_977b::__Cr_ctor_in_place_t_tuple_fff1_ref_3ecca(
            this as *mut __optional_storage_base_977b,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dff5a(this: *mut Self) {
        __optional_storage_base_977b::__Cr_dtor_e197e(this as *mut __optional_storage_base_977b);
    }
}

impl __optional_copy_base_e828 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __optional_storage_base_99a1::ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
            this as *mut __optional_storage_base_99a1,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fa3f3(this: *mut Self) {
        __optional_storage_base_99a1::__Cr_dtor_f0ee4(this as *mut __optional_storage_base_99a1);
    }
}

impl __optional_copy_base_e3ee {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_83252(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_storage_base_a19d::__Cr_ctor_in_place_t_tuple_4b37_ref_3478b(
            this as *mut __optional_storage_base_a19d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_6dacc(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_storage_base_a19d::__Cr_ctor_in_place_t_tuple_4b37_ref_43eb2(
            this as *mut __optional_storage_base_a19d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_edef8(this: *mut Self) {
        __optional_storage_base_a19d::__Cr_dtor_59b37(this as *mut __optional_storage_base_a19d);
    }
}

impl __optional_copy_base_feda {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_b5bbe(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_storage_base_f747::__Cr_ctor_in_place_t_tuple_7018_ref_2efa5(
            this as *mut __optional_storage_base_f747,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_9b928(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_storage_base_f747::__Cr_ctor_in_place_t_tuple_7018_ref_c4bba(
            this as *mut __optional_storage_base_f747,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_740a9(this: *mut Self) {
        __optional_storage_base_f747::__Cr_dtor_60f9a(this as *mut __optional_storage_base_f747);
    }
}

impl __optional_copy_base_23fc {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __optional_storage_base_d215::ctor_in_place_t_tuple_a178_ref(this as *mut __optional_storage_base_d215, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ed959(this: *mut Self) {
        __optional_storage_base_d215::__Cr_dtor_4d78c(this as *mut __optional_storage_base_d215);
    }
}

impl __optional_copy_base_70a9 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_98f72(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_storage_base_cf88::__Cr_ctor_in_place_t_tuple_5bd2_ref_d98a8(
            this as *mut __optional_storage_base_cf88,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_4099c(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_storage_base_cf88::__Cr_ctor_in_place_t_tuple_5bd2_ref_99c0c(
            this as *mut __optional_storage_base_cf88,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1ca1b(this: *mut Self) {
        __optional_storage_base_cf88::__Cr_dtor_16662(this as *mut __optional_storage_base_cf88);
    }
}

impl __optional_copy_base_32d3 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_2b592(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_storage_base_0aaf::__Cr_ctor_in_place_t_tuple_44cc_ref_756dd(
            this as *mut __optional_storage_base_0aaf,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_5bd53(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_storage_base_0aaf::__Cr_ctor_in_place_t_tuple_44cc_ref_00388(
            this as *mut __optional_storage_base_0aaf,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_423df(this: *mut Self) {
        __optional_storage_base_0aaf::__Cr_dtor_06703(this as *mut __optional_storage_base_0aaf);
    }
}

impl __optional_copy_base_tuple_string_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_889cf(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_storage_base_tuple_string_CopyableAny::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_6ec71(
            this as *mut __optional_storage_base_tuple_string_CopyableAny,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_3a040(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_storage_base_tuple_string_CopyableAny::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_30315(
            this as *mut __optional_storage_base_tuple_string_CopyableAny,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4d8dc(this: *mut Self) {
        __optional_storage_base_tuple_string_CopyableAny::__Cr_dtor_4c509(
            this as *mut __optional_storage_base_tuple_string_CopyableAny,
        );
    }
}

impl __optional_copy_base_tuple_string_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_3d83a(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_string_string,
    ) {
        __optional_storage_base_tuple_string_string::__Cr_ctor_in_place_t_tuple_string_string_ref_d8b70(
            this as *mut __optional_storage_base_tuple_string_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_2fe20(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_storage_base_tuple_string_string::__Cr_ctor_in_place_t_tuple_string_string_ref_f8e05(
            this as *mut __optional_storage_base_tuple_string_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_976a8(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_storage_base_tuple_string_string::__Cr_ctor_in_place_t_tuple_string_string_ref_9373c(
            this as *mut __optional_storage_base_tuple_string_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63c19(this: *mut Self) {
        __optional_storage_base_tuple_string_string::__Cr_dtor_f6607(
            this as *mut __optional_storage_base_tuple_string_string,
        );
    }
}

impl __optional_copy_base_tuple_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_4edf9(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_storage_base_tuple_string::__Cr_ctor_in_place_t_tuple_string_ref_8b602(
            this as *mut __optional_storage_base_tuple_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_c3bad(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_storage_base_tuple_string::__Cr_ctor_in_place_t_tuple_string_ref_d1dea(
            this as *mut __optional_storage_base_tuple_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_da018(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_storage_base_tuple_string::__Cr_ctor_in_place_t_tuple_string_ref_6e787(
            this as *mut __optional_storage_base_tuple_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9f768(this: *mut Self) {
        __optional_storage_base_tuple_string::__Cr_dtor_8f265(this as *mut __optional_storage_base_tuple_string);
    }
}

impl __optional_copy_base_b640 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_52547(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_storage_base_2626::__Cr_new_in_place_t_tuple_8356_ref_2c263(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_2ba90(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_storage_base_2626::__Cr_new_in_place_t_tuple_8356_ref_c3f68(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_713d8(this: *mut Self) {
        __optional_storage_base_2626::__Cr_dtor_2b2f4(this as *mut __optional_storage_base_2626);
    }
}

impl __optional_copy_base_tuple_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_a6b00(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_tuple_tuple_CopyableAny::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_08bdf(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_4f027(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_tuple_tuple_CopyableAny::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_23ae1(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6810c(this: *mut Self) {
        __optional_storage_base_tuple_tuple_CopyableAny::__Cr_dtor_41e6a(
            this as *mut __optional_storage_base_tuple_tuple_CopyableAny,
        );
    }
}

impl __optional_copy_base_a803 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_8b990(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_storage_base_1884::__Cr_ctor_in_place_t_tuple_59d1_ref_9658f(
            this as *mut __optional_storage_base_1884,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_53bc4(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_storage_base_1884::__Cr_ctor_in_place_t_tuple_59d1_ref_53113(
            this as *mut __optional_storage_base_1884,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_36441(this: *mut Self) {
        __optional_storage_base_1884::__Cr_dtor_cb702(this as *mut __optional_storage_base_1884);
    }
}

impl __optional_copy_base_fe81 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_f4b2f(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_storage_base_5ded::__Cr_ctor_in_place_t_tuple_d73d_ref_88d39(
            this as *mut __optional_storage_base_5ded,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_0da23(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_storage_base_5ded::__Cr_ctor_in_place_t_tuple_d73d_ref_25347(
            this as *mut __optional_storage_base_5ded,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eceb7(this: *mut Self) {
        __optional_storage_base_5ded::__Cr_dtor_b2eb6(this as *mut __optional_storage_base_5ded);
    }
}

impl __optional_copy_base_tuple_vector_i32_i32_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_vector_i32_i32_ref(p1: in_place_t, p2: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __optional_storage_base_tuple_vector_i32_i32::new_in_place_t_tuple_vector_i32_i32_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_6ab89(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_vector_i32_i32,
    ) {
        __optional_storage_base_tuple_vector_i32_i32::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_02484(
            this as *mut __optional_storage_base_tuple_vector_i32_i32,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_c1d1b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_vector_i32_i32,
    ) {
        __optional_storage_base_tuple_vector_i32_i32::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_9193a(
            this as *mut __optional_storage_base_tuple_vector_i32_i32,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1fd48(this: *mut Self) {
        __optional_storage_base_tuple_vector_i32_i32::__Cr_dtor_82a4a(
            this as *mut __optional_storage_base_tuple_vector_i32_i32,
        );
    }
}

impl __optional_copy_base_73cb {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4c18f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_storage_base_8018::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_b25f0(
            this as *mut __optional_storage_base_8018,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_527af(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_storage_base_8018::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4d1d5(
            this as *mut __optional_storage_base_8018,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_346be(this: *mut Self) {
        __optional_storage_base_8018::__Cr_dtor_92c89(this as *mut __optional_storage_base_8018);
    }
}

impl __optional_copy_base_ce78 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_ee9a4(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_storage_base_0265::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_d0731(
            this as *mut __optional_storage_base_0265,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_d5502(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_storage_base_0265::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_a786b(
            this as *mut __optional_storage_base_0265,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_52684(this: *mut Self) {
        __optional_storage_base_0265::__Cr_dtor_b84a2(this as *mut __optional_storage_base_0265);
    }
}

impl __optional_copy_base_7713 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_09ac3(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_storage_base_2588::__Cr_ctor_in_place_t_variant_d3fa_ref_cef67(
            this as *mut __optional_storage_base_2588,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_9d440(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_storage_base_2588::__Cr_ctor_in_place_t_variant_d3fa_ref_043ef(
            this as *mut __optional_storage_base_2588,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8c286(this: *mut Self) {
        __optional_storage_base_2588::__Cr_dtor_be3c9(this as *mut __optional_storage_base_2588);
    }
}

impl __optional_copy_base_1867 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_3453f(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_storage_base_58c0::__Cr_ctor_in_place_t_variant_e1d0_ref_70dd3(
            this as *mut __optional_storage_base_58c0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_adb19(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_storage_base_58c0::__Cr_ctor_in_place_t_variant_e1d0_ref_f366a(
            this as *mut __optional_storage_base_58c0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_603e0(this: *mut Self) {
        __optional_storage_base_58c0::__Cr_dtor_3e223(this as *mut __optional_storage_base_58c0);
    }
}

impl __optional_copy_base_cc07 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_41f77(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_storage_base_d835::__Cr_ctor_in_place_t_variant_00fe_ref_e49eb(
            this as *mut __optional_storage_base_d835,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_0bb52(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_storage_base_d835::__Cr_ctor_in_place_t_variant_00fe_ref_2221d(
            this as *mut __optional_storage_base_d835,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7585a(this: *mut Self) {
        __optional_storage_base_d835::__Cr_dtor_4459c(this as *mut __optional_storage_base_d835);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_215b {
    pub base: __optional_storage_base_0411,
}

impl __optional_copy_base_215b {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_d6616(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_storage_base_0411::__Cr_ctor_in_place_t_variant_37e9_ref_945ed(
            this as *mut __optional_storage_base_0411,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_733bb(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_storage_base_0411::__Cr_ctor_in_place_t_variant_37e9_ref_ee26a(
            this as *mut __optional_storage_base_0411,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_0411::dtor(this as *mut __optional_storage_base_0411);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_0411::new() } }
}

impl __optional_copy_base_vector_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_3cc7f(this: *mut Self) {
        __optional_storage_base_vector_string::__Cr_dtor_2b76f(this as *mut __optional_storage_base_vector_string);
    }
}

impl __optional_copy_base_vector_u8_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_d4826(this: *mut Self, p1: in_place_t, p2: *const vector_JsType) {
        __optional_storage_base_vector_u8::__Cr_ctor_in_place_t_vector_u8_ref_40c8a(
            this as *mut __optional_storage_base_vector_u8,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_70773(this: *mut Self, p1: in_place_t, p2: *mut vector_JsType) {
        __optional_storage_base_vector_u8::__Cr_ctor_in_place_t_vector_u8_ref_3f9fb(
            this as *mut __optional_storage_base_vector_u8,
            p1,
            p2,
        );
    }
}

impl __optional_copy_base_IsolateWrapper_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_415d5(this: *mut Self) {
        __optional_storage_base_IsolateWrapper::__Cr_dtor_73bb2(this as *mut __optional_storage_base_IsolateWrapper);
    }
}

impl __optional_copy_base_Ptr_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_6bfe3(this: *mut Self) {
        __optional_storage_base_Ptr::__Cr_dtor_1bf30(this as *mut __optional_storage_base_Ptr);
    }
}

impl __optional_copy_base_HandleScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_92f33(this: *mut Self) {
        __optional_storage_base_HandleScope::__Cr_dtor_5567d(this as *mut __optional_storage_base_HandleScope);
    }
}

impl __optional_copy_base_PersistentHandlesScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cd1e5(this: *mut Self) {
        __optional_storage_base_PersistentHandlesScope::__Cr_dtor_5af12(
            this as *mut __optional_storage_base_PersistentHandlesScope,
        );
    }
}

impl __optional_copy_base_ZoneVector_CopyAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b2ce5(this: *mut Self) {
        __optional_storage_base_ZoneVector_CopyAssignable::__Cr_dtor_25dac(
            this as *mut __optional_storage_base_ZoneVector_CopyAssignable,
        );
    }
}

impl __optional_copy_base_ZoneVector_MoveAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_51391(this: *mut Self) {
        __optional_storage_base_ZoneVector_MoveAssignable::__Cr_dtor_43f00(
            this as *mut __optional_storage_base_ZoneVector_MoveAssignable,
        );
    }
}

impl __optional_copy_base_ZoneVector_NotAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff03d(this: *mut Self) {
        __optional_storage_base_ZoneVector_NotAssignable::__Cr_dtor_75618(
            this as *mut __optional_storage_base_ZoneVector_NotAssignable,
        );
    }
}

impl __optional_copy_base_7740 {
    #[inline]
    pub unsafe fn __Cr_dtor_3c78b(this: *mut Self) {
        __optional_storage_base_bdab::__Cr_dtor_1dc5f(this as *mut __optional_storage_base_bdab);
    }
}

impl __optional_copy_base_52dd {
    #[inline]
    pub unsafe fn __Cr_dtor_ceb90(this: *mut Self) {
        __optional_storage_base_c970::__Cr_dtor_1ad2d(this as *mut __optional_storage_base_c970);
    }
}

impl __optional_copy_base_8c96 {
    #[inline]
    pub unsafe fn __Cr_dtor_2ad58(this: *mut Self) {
        __optional_storage_base_5eee::__Cr_dtor_ec726(this as *mut __optional_storage_base_5eee);
    }
}

impl __optional_copy_base_c278 {
    #[inline]
    pub unsafe fn __Cr_dtor_e7b1d(this: *mut Self) {
        __optional_storage_base_2c9d::__Cr_dtor_8efb9(this as *mut __optional_storage_base_2c9d);
    }
}

impl __optional_copy_base_0771 {
    #[inline]
    pub unsafe fn __Cr_dtor_c8bb5(this: *mut Self) {
        __optional_storage_base_bb49::__Cr_dtor_491f6(this as *mut __optional_storage_base_bb49);
    }
}

impl __optional_copy_base_7cef {
    #[inline]
    pub unsafe fn __Cr_dtor_ce452(this: *mut Self) {
        __optional_storage_base_a543::__Cr_dtor_9afd0(this as *mut __optional_storage_base_a543);
    }
}

impl __optional_copy_base_e86d {
    #[inline]
    pub unsafe fn __Cr_dtor_b33d7(this: *mut Self) {
        __optional_storage_base_94cd::__Cr_dtor_fa0d8(this as *mut __optional_storage_base_94cd);
    }
}

impl __optional_copy_base_3c76 {
    #[inline]
    pub unsafe fn __Cr_dtor_a329c(this: *mut Self) {
        __optional_storage_base_cb9a::__Cr_dtor_54d87(this as *mut __optional_storage_base_cb9a);
    }
}

impl __optional_copy_base_6a1d {
    #[inline]
    pub unsafe fn __Cr_dtor_7c16c(this: *mut Self) {
        __optional_storage_base_f2ae::__Cr_dtor_97cd3(this as *mut __optional_storage_base_f2ae);
    }
}

impl __optional_copy_base_ddce {
    #[inline]
    pub unsafe fn __Cr_dtor_4f932(this: *mut Self) {
        __optional_storage_base_5e5a::__Cr_dtor_03c31(this as *mut __optional_storage_base_5e5a);
    }
}

impl __optional_copy_base_e144 {
    #[inline]
    pub unsafe fn __Cr_dtor_e3d7b(this: *mut Self) {
        __optional_storage_base_9025::__Cr_dtor_927c6(this as *mut __optional_storage_base_9025);
    }
}

impl __optional_copy_base_fc64 {
    #[inline]
    pub unsafe fn __Cr_dtor_58609(this: *mut Self) {
        __optional_storage_base_4445::__Cr_dtor_39c2f(this as *mut __optional_storage_base_4445);
    }
}

impl __optional_copy_base_216e {
    #[inline]
    pub unsafe fn __Cr_dtor_43c13(this: *mut Self) {
        __optional_storage_base_08e8::__Cr_dtor_8dc8f(this as *mut __optional_storage_base_08e8);
    }
}

impl __optional_copy_base_4d1c {
    #[inline]
    pub unsafe fn __Cr_dtor_fdce2(this: *mut Self) {
        __optional_storage_base_8493::__Cr_dtor_0b58b(this as *mut __optional_storage_base_8493);
    }
}

impl __optional_copy_base_CodeSpaceWriteScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_093ce(this: *mut Self) {
        __optional_storage_base_CodeSpaceWriteScope::__Cr_dtor_53372(
            this as *mut __optional_storage_base_CodeSpaceWriteScope,
        );
    }
}

impl __optional_copy_base_DictionaryEntry_vector_u8_0 {
    #[inline]
    pub unsafe fn ctor___optional_copy_base_DictionaryEntry_vector_u8_0_ref(this: *mut Self, __opt: *const Self) {
        let made_1 = __optional_storage_base_DictionaryEntry_vector_u8::__Cr_new_0e901();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_storage_base_DictionaryEntry_vector_u8, base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_DictionaryEntry_vector_u8::__construct_from_266e(
            this as *mut __optional_storage_base_DictionaryEntry_vector_u8,
            __opt,
        );
    }
}

impl __optional_move_base_Span_const_IRObject_1 {
    #[inline]
    pub unsafe fn new_in_place_t_vector_IRObject_ref(p1: in_place_t, p2: *const vector_IRObject) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<Span<IRObject>>::new_in_place_t_vector_IRObject_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_bool_1 {
    #[inline]
    pub unsafe fn new_in_place_t___bit_reference_vector_bool_1_ref(
        p1: in_place_t,
        p2: __bit_reference<vector_bool>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<bool>::new_in_place_t___bit_reference_vector_bool_1_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_a9cd6(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_copy_base_CopyableAny_0::__Cr_new_in_place_t_CopyableAny_ref_5267f(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_d2835(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_copy_base_CopyableAny_0::__Cr_new_in_place_t_CopyableAny_ref_cdc8d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7bd15(this: *mut Self) {
        __optional_copy_base_CopyableAny_0::__Cr_dtor_ac393(this as *mut __optional_copy_base_CopyableAny_0);
    }
}

impl __optional_move_base_DictionaryEntry_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_DictionaryEntry_string_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __optional_copy_base_DictionaryEntry_string_0::ctor_in_place_t_DictionaryEntry_string_ref(
            this as *mut __optional_copy_base_DictionaryEntry_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a2f2a(this: *mut Self) {
        __optional_copy_base_DictionaryEntry_string_0::__Cr_dtor_2a606(
            this as *mut __optional_copy_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_DictionaryEntry_string_0_r_25c15(this: *mut Self, p1: *const Self) {
        __optional_copy_base_DictionaryEntry_string_0::ctor___optional_copy_base_DictionaryEntry_string_0_ref(
            this as *mut __optional_copy_base_DictionaryEntry_string_0,
            p1 as *const __optional_copy_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_DictionaryEntry_string_0_r_fb948(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_DictionaryEntry_string_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_DictionaryEntry_string_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_DictionaryEntry_string::__construct_from_370f(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_Input_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_db41d(this: *mut Self) {
        __optional_copy_base_Input_0::__Cr_dtor_2e7d3(this as *mut __optional_copy_base_Input_0);
    }
}

impl __optional_move_base_ASTNode_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_ea4ce(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_copy_base_ASTNode_0::__Cr_ctor_in_place_t_ASTNode_ref_34f62(
            this as *mut __optional_copy_base_ASTNode_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_f19c4(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_copy_base_ASTNode_0::__Cr_ctor_in_place_t_ASTNode_ref_3fc9f(
            this as *mut __optional_copy_base_ASTNode_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d3be8(this: *mut Self) {
        __optional_copy_base_ASTNode_0::__Cr_dtor_7a088(this as *mut __optional_copy_base_ASTNode_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_ASTNode_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_ASTNode_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_ASTNode_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_ASTNode::__construct_from___optional_move_base_ASTNode_0(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl __optional_move_base_IRObject_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_IRObject_ref(this: *mut Self, p1: in_place_t, p2: *mut IRObject) {
        __optional_copy_base_IRObject_0::ctor_in_place_t_IRObject_ref(
            this as *mut __optional_copy_base_IRObject_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b596f(this: *mut Self) {
        __optional_copy_base_IRObject_0::__Cr_dtor_caa84(this as *mut __optional_copy_base_IRObject_0);
    }
}

impl __Cr___optional_move_base_function_fn_0_aeb64 {
    #[inline]
    pub unsafe fn __Cr_dtor_814f2(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_98950::__Cr_dtor_75fe8(
            this as *mut __Cr___optional_copy_base_function_fn_0_98950,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_e9b2c(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_98950::__Cr_ctor___optional_copy_base_function_fn_0_ref_9f7df(
            this as *mut __Cr___optional_copy_base_function_fn_0_98950,
            p1 as *const __Cr___optional_copy_base_function_fn_0_98950,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_7d9f2(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_98950::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_98950, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_e6a00::__construct_from_2f4e(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_d61fb {
    #[inline]
    pub unsafe fn __Cr_dtor_6c9fd(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_ed126::__Cr_dtor_1ca91(
            this as *mut __Cr___optional_copy_base_function_fn_0_ed126,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_23f25(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_ed126::__Cr_ctor___optional_copy_base_function_fn_0_ref_51dc1(
            this as *mut __Cr___optional_copy_base_function_fn_0_ed126,
            p1 as *const __Cr___optional_copy_base_function_fn_0_ed126,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_8e95d(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_ed126::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_ed126, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_5697c::__construct_from_1b86(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_05980 {
    #[inline]
    pub unsafe fn __Cr_dtor_af202(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_333c5::__Cr_dtor_4f15a(
            this as *mut __Cr___optional_copy_base_function_fn_0_333c5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_6f6d2(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_333c5::__Cr_ctor___optional_copy_base_function_fn_0_ref_3473a(
            this as *mut __Cr___optional_copy_base_function_fn_0_333c5,
            p1 as *const __Cr___optional_copy_base_function_fn_0_333c5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_c844a(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_333c5::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_333c5, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_3a3a3::__construct_from_7038(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_05c26 {
    #[inline]
    pub unsafe fn __Cr_dtor_2edf2(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_4626c::__Cr_dtor_e4e30(
            this as *mut __Cr___optional_copy_base_function_fn_0_4626c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_2bf69(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_4626c::__Cr_ctor___optional_copy_base_function_fn_0_ref_46119(
            this as *mut __Cr___optional_copy_base_function_fn_0_4626c,
            p1 as *const __Cr___optional_copy_base_function_fn_0_4626c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_8d986(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_4626c::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_4626c, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_21f0c::__construct_from_f0cf(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_041b3 {
    #[inline]
    pub unsafe fn __Cr_dtor_58ecc(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_fdce0::__Cr_dtor_d8a62(
            this as *mut __Cr___optional_copy_base_function_fn_0_fdce0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_2d025(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_fdce0::__Cr_ctor___optional_copy_base_function_fn_0_ref_85eb4(
            this as *mut __Cr___optional_copy_base_function_fn_0_fdce0,
            p1 as *const __Cr___optional_copy_base_function_fn_0_fdce0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_f8997(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_fdce0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_fdce0, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_f2428::__construct_from_1f55(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_59743 {
    #[inline]
    pub unsafe fn __Cr_dtor_88cd2(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_158eb::__Cr_dtor_8ea47(
            this as *mut __Cr___optional_copy_base_function_fn_0_158eb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0cc62(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_158eb::__Cr_dtor_668e0(
            this as *mut __Cr___optional_copy_base_function_fn_0_158eb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_ec6aa(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_158eb::__Cr_ctor___optional_copy_base_function_fn_0_ref_50c40(
            this as *mut __Cr___optional_copy_base_function_fn_0_158eb,
            p1 as *const __Cr___optional_copy_base_function_fn_0_158eb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_f08fa(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_158eb::__Cr_ctor___optional_copy_base_function_fn_0_ref_dab3e(
            this as *mut __Cr___optional_copy_base_function_fn_0_158eb,
            p1 as *const __Cr___optional_copy_base_function_fn_0_158eb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_9ae05(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_158eb::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_158eb, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ffc03::__construct_from_f004(&raw mut (*this).base.base, __opt);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_9a3cd(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_158eb::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_158eb, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ffc03::__construct_from_8483(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_5708a {
    #[inline]
    pub unsafe fn __Cr_dtor_5fb54(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_e64a1::__Cr_dtor_39cd0(
            this as *mut __Cr___optional_copy_base_function_fn_0_e64a1,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_43e2e(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_e64a1::__Cr_ctor___optional_copy_base_function_fn_0_ref_84370(
            this as *mut __Cr___optional_copy_base_function_fn_0_e64a1,
            p1 as *const __Cr___optional_copy_base_function_fn_0_e64a1,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_ee258(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_e64a1::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_e64a1, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_eb569::__construct_from_6583(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_61f0d {
    #[inline]
    pub unsafe fn __Cr_dtor_794c1(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_c2227::__Cr_dtor_72856(
            this as *mut __Cr___optional_copy_base_function_fn_0_c2227,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_26d30(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_c2227::__Cr_ctor___optional_copy_base_function_fn_0_ref_4d83b(
            this as *mut __Cr___optional_copy_base_function_fn_0_c2227,
            p1 as *const __Cr___optional_copy_base_function_fn_0_c2227,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_fb230(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_c2227::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_c2227, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_d8adc::__construct_from_c16b(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_4254d {
    #[inline]
    pub unsafe fn __Cr_dtor_0fc2d(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_2f09f::__Cr_dtor_897c5(
            this as *mut __Cr___optional_copy_base_function_fn_0_2f09f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_2e995(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_2f09f::__Cr_ctor___optional_copy_base_function_fn_0_ref_1a369(
            this as *mut __Cr___optional_copy_base_function_fn_0_2f09f,
            p1 as *const __Cr___optional_copy_base_function_fn_0_2f09f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_aae51(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_2f09f::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_2f09f, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7f817::__construct_from_b4df(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_8f57a {
    #[inline]
    pub unsafe fn __Cr_dtor_54739(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_4c10d::__Cr_dtor_36a63(
            this as *mut __Cr___optional_copy_base_function_fn_0_4c10d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_ad69c(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_4c10d::__Cr_ctor___optional_copy_base_function_fn_0_ref_9dcca(
            this as *mut __Cr___optional_copy_base_function_fn_0_4c10d,
            p1 as *const __Cr___optional_copy_base_function_fn_0_4c10d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_1af3d(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_4c10d::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_4c10d, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_09bb6::__construct_from_b594(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_daac4 {
    #[inline]
    pub unsafe fn __Cr_dtor_5e766(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_93c9a::__Cr_dtor_ad432(
            this as *mut __Cr___optional_copy_base_function_fn_0_93c9a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_94794(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_93c9a::__Cr_ctor___optional_copy_base_function_fn_0_ref_e20b1(
            this as *mut __Cr___optional_copy_base_function_fn_0_93c9a,
            p1 as *const __Cr___optional_copy_base_function_fn_0_93c9a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_b8d13(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_93c9a::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_93c9a, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7e4cb::__construct_from_3a04(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_c7c1e {
    #[inline]
    pub unsafe fn __Cr_dtor_634e6(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_929c3::__Cr_dtor_398d9(
            this as *mut __Cr___optional_copy_base_function_fn_0_929c3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_9a658(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_929c3::__Cr_ctor___optional_copy_base_function_fn_0_ref_20217(
            this as *mut __Cr___optional_copy_base_function_fn_0_929c3,
            p1 as *const __Cr___optional_copy_base_function_fn_0_929c3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_b4232(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_929c3::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_929c3, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_7d85a::__construct_from_7f50(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_3b50f {
    #[inline]
    pub unsafe fn __Cr_dtor_dc6a1(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_bc7b8::__Cr_dtor_333bc(
            this as *mut __Cr___optional_copy_base_function_fn_0_bc7b8,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_1c2db(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_bc7b8::__Cr_ctor___optional_copy_base_function_fn_0_ref_739b9(
            this as *mut __Cr___optional_copy_base_function_fn_0_bc7b8,
            p1 as *const __Cr___optional_copy_base_function_fn_0_bc7b8,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_8c647(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_bc7b8::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_bc7b8, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_ac99f::__construct_from_3433(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_5dff5 {
    #[inline]
    pub unsafe fn __Cr_dtor_40758(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_6a44d::__Cr_dtor_88279(
            this as *mut __Cr___optional_copy_base_function_fn_0_6a44d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_1211c(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_6a44d::__Cr_ctor___optional_copy_base_function_fn_0_ref_2955b(
            this as *mut __Cr___optional_copy_base_function_fn_0_6a44d,
            p1 as *const __Cr___optional_copy_base_function_fn_0_6a44d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_b8e30(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_6a44d::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_6a44d, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_1fc40::__construct_from_1519(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_02ecb {
    #[inline]
    pub unsafe fn __Cr_dtor_149c3(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_930d2::__Cr_dtor_368cd(
            this as *mut __Cr___optional_copy_base_function_fn_0_930d2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_154d4(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_930d2::__Cr_ctor___optional_copy_base_function_fn_0_ref_dce60(
            this as *mut __Cr___optional_copy_base_function_fn_0_930d2,
            p1 as *const __Cr___optional_copy_base_function_fn_0_930d2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_a040f(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_930d2::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_930d2, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_f4eef::__construct_from_57ad(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_af260 {
    #[inline]
    pub unsafe fn __Cr_dtor_4e22e(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_25bed::__Cr_dtor_0e9d3(
            this as *mut __Cr___optional_copy_base_function_fn_0_25bed,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_dab87(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_25bed::__Cr_ctor___optional_copy_base_function_fn_0_ref_99d0e(
            this as *mut __Cr___optional_copy_base_function_fn_0_25bed,
            p1 as *const __Cr___optional_copy_base_function_fn_0_25bed,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_d582c(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_25bed::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_25bed, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_15532::__construct_from_bf3d(&raw mut (*this).base.base, __opt);
    }
}

impl __Cr___optional_move_base_function_fn_0_5ce75 {
    #[inline]
    pub unsafe fn __Cr_dtor_6d949(this: *mut Self) {
        __Cr___optional_copy_base_function_fn_0_9475f::__Cr_dtor_e21ed(
            this as *mut __Cr___optional_copy_base_function_fn_0_9475f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_ab540(this: *mut Self, p1: *const Self) {
        __Cr___optional_copy_base_function_fn_0_9475f::__Cr_ctor___optional_copy_base_function_fn_0_ref_49671(
            this as *mut __Cr___optional_copy_base_function_fn_0_9475f,
            p1 as *const __Cr___optional_copy_base_function_fn_0_9475f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_base_function_fn_0_ref_42e2d(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_function_fn_0_9475f::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__Cr___optional_copy_base_function_fn_0_9475f, base.base.__engaged_) + size_of::<bool>(),
        );
        __Cr___optional_storage_base_function_fn_4f020::__construct_from_1ed9(&raw mut (*this).base.base, __opt);
    }
}

impl __optional_move_base_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, p2: *mut list_CopyableAny) {
        __optional_copy_base_list_CopyableAny_0::ctor_in_place_t_list_CopyableAny_ref(
            this as *mut __optional_copy_base_list_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e4fc7(this: *mut Self) {
        __optional_copy_base_list_CopyableAny_0::__Cr_dtor_51db7(this as *mut __optional_copy_base_list_CopyableAny_0);
    }
}

impl __optional_move_base_list_ElementOfImplCorpusType_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_ElementOfImplCorpusType,
    ) {
        __optional_copy_base_list_ElementOfImplCorpusType_0::ctor_in_place_t_list_ElementOfImplCorpusType_ref(
            this as *mut __optional_copy_base_list_ElementOfImplCorpusType_0,
            p1,
            p2,
        );
    }
}

impl __optional_move_base_list_i32_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_i32_ref(this: *mut Self, p1: in_place_t, p2: *mut list_i32) {
        __optional_copy_base_list_i32_0::ctor_in_place_t_list_i32_ref(
            this as *mut __optional_copy_base_list_i32_0,
            p1,
            p2,
        );
    }
}

impl __optional_move_base_193f {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_6dd3_ref(this: *mut Self, p1: in_place_t, p2: *mut list_6dd3) {
        __optional_copy_base_6437::ctor_in_place_t_list_6dd3_ref(this as *mut __optional_copy_base_6437, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_73383(this: *mut Self) {
        __optional_copy_base_6437::__Cr_dtor_2b3bf(this as *mut __optional_copy_base_6437);
    }
}

impl __optional_move_base_list_tuple_string_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_tuple_string_CopyableAny,
    ) {
        __optional_copy_base_list_tuple_string_CopyableAny_0::ctor_in_place_t_list_tuple_string_CopyableAny_ref(
            this as *mut __optional_copy_base_list_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_22634(this: *mut Self) {
        __optional_copy_base_list_tuple_string_CopyableAny_0::__Cr_dtor_3d0c0(
            this as *mut __optional_copy_base_list_tuple_string_CopyableAny_0,
        );
    }
}

impl __optional_move_base_a676 {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_c7b7_ref(this: *mut Self, p1: in_place_t, p2: *mut list_c7b7) {
        __optional_copy_base_f52b::ctor_in_place_t_list_c7b7_ref(this as *mut __optional_copy_base_f52b, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8b9bc(this: *mut Self) {
        __optional_copy_base_f52b::__Cr_dtor_60bf9(this as *mut __optional_copy_base_f52b);
    }
}

impl __optional_move_base_7014 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_0edce(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_copy_base_60df::__Cr_ctor_in_place_t_list_24c3_ref_90163(
            this as *mut __optional_copy_base_60df,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_ae23a(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_copy_base_60df::__Cr_ctor_in_place_t_list_24c3_ref_495f6(
            this as *mut __optional_copy_base_60df,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8c296(this: *mut Self) {
        __optional_copy_base_60df::__Cr_dtor_d89ac(this as *mut __optional_copy_base_60df);
    }
}

impl __optional_move_base_20a9 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_97615(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_copy_base_11c0::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_a09ee(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_0a16e(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_copy_base_11c0::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_b7061(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6ca40(this: *mut Self) {
        __optional_copy_base_11c0::__Cr_dtor_ca76b(this as *mut __optional_copy_base_11c0);
    }
}

impl __optional_move_base_5ba3 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_3a1c8(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_copy_base_2377::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_90a98(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_89568(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_copy_base_2377::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_eb0a4(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_99986(this: *mut Self) {
        __optional_copy_base_2377::__Cr_dtor_a3113(this as *mut __optional_copy_base_2377);
    }
}

impl __optional_move_base_tuple_CopyableAny_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_82382(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_copy_base_tuple_CopyableAny_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_96fdc(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_d6813(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_copy_base_tuple_CopyableAny_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_e89a6(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_beccb(this: *mut Self) {
        __optional_copy_base_tuple_CopyableAny_CopyableAny_0::__Cr_dtor_8f29a(
            this as *mut __optional_copy_base_tuple_CopyableAny_CopyableAny_0,
        );
    }
}

impl __optional_move_base_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_a9faa(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_copy_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_9fca5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_11c86(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_copy_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_24e0e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78de4(this: *mut Self) {
        __optional_copy_base_tuple_CopyableAny_0::__Cr_dtor_86057(
            this as *mut __optional_copy_base_tuple_CopyableAny_0,
        );
    }
}

impl __optional_move_base_df00 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_2e407(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_copy_base_1235::__Cr_new_in_place_t_tuple_b38f_ref_af886(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_f46d6(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_copy_base_1235::__Cr_new_in_place_t_tuple_b38f_ref_03baf(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_757f8(this: *mut Self) {
        __optional_copy_base_1235::__Cr_dtor_c893e(this as *mut __optional_copy_base_1235);
    }
}

impl __optional_move_base_b5c6 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_2403b(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_copy_base_96f0::__Cr_new_in_place_t_tuple_1705_ref_d2d22(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_ef531(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_copy_base_96f0::__Cr_new_in_place_t_tuple_1705_ref_f1326(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7a06(this: *mut Self) {
        __optional_copy_base_96f0::__Cr_dtor_af1c4(this as *mut __optional_copy_base_96f0);
    }
}

impl __optional_move_base_0b0c {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_8a5a4(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_copy_base_058c::__Cr_new_in_place_t_tuple_c20e_ref_af186(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_4a66d(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_copy_base_058c::__Cr_new_in_place_t_tuple_c20e_ref_14b89(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2db7(this: *mut Self) {
        __optional_copy_base_058c::__Cr_dtor_2975b(this as *mut __optional_copy_base_058c);
    }
}

impl __optional_move_base_97d7 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_88b90(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_copy_base_e344::__Cr_new_in_place_t_tuple_5abf_ref_64104(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_00c48(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_copy_base_e344::__Cr_new_in_place_t_tuple_5abf_ref_f1915(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d83a(this: *mut Self) {
        __optional_copy_base_e344::__Cr_dtor_eea60(this as *mut __optional_copy_base_e344);
    }
}

impl __optional_move_base_c03d {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_5b516(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_copy_base_d8a0::__Cr_ctor_in_place_t_tuple_8723_ref_fa3b0(
            this as *mut __optional_copy_base_d8a0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_8c842(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_copy_base_d8a0::__Cr_ctor_in_place_t_tuple_8723_ref_171e0(
            this as *mut __optional_copy_base_d8a0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_01af8(this: *mut Self) {
        __optional_copy_base_d8a0::__Cr_dtor_c72c3(this as *mut __optional_copy_base_d8a0);
    }
}

impl __optional_move_base_df65 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_aab3b(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_copy_base_9b7d::__Cr_new_in_place_t_tuple_292b_ref_b238d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_cab44(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_copy_base_9b7d::__Cr_new_in_place_t_tuple_292b_ref_c9d31(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5500a(this: *mut Self) {
        __optional_copy_base_9b7d::__Cr_dtor_ff799(this as *mut __optional_copy_base_9b7d);
    }
}

impl __optional_move_base_5783 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_08110(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_copy_base_7656::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_99a39(
            this as *mut __optional_copy_base_7656,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_03006(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_copy_base_7656::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_c64bd(
            this as *mut __optional_copy_base_7656,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d29da(this: *mut Self) {
        __optional_copy_base_7656::__Cr_dtor_11079(this as *mut __optional_copy_base_7656);
    }
}

impl __optional_move_base_tuple_i32_i32_vector_u8_bool_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: __optional_copy_base_tuple_i32_i32_vector_u8_bool_0::new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_32426(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_copy_base_tuple_i32_i32_vector_u8_bool_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_39c09(this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_bool_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_b5a24(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_copy_base_tuple_i32_i32_vector_u8_bool_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_ee43c(this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_bool_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b48ae(this: *mut Self) {
        __optional_copy_base_tuple_i32_i32_vector_u8_bool_0::__Cr_dtor_6574d(
            this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_bool_0,
        );
    }
}

impl __optional_move_base_tuple_i32_i32_vector_u8_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_ref(p1: in_place_t, p2: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __optional_copy_base_tuple_i32_i32_vector_u8_0::new_in_place_t_tuple_i32_i32_vector_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_ce1bc(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8,
    ) {
        __optional_copy_base_tuple_i32_i32_vector_u8_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_2d74a(
            this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_0d240(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8,
    ) {
        __optional_copy_base_tuple_i32_i32_vector_u8_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_cc411(
            this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e9b0d(this: *mut Self) {
        __optional_copy_base_tuple_i32_i32_vector_u8_0::__Cr_dtor_2fc53(
            this as *mut __optional_copy_base_tuple_i32_i32_vector_u8_0,
        );
    }
}

impl __optional_move_base_tuple_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __optional_copy_base_tuple_list_CopyableAny_0::ctor_in_place_t_tuple_list_CopyableAny_ref(
            this as *mut __optional_copy_base_tuple_list_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0054b(this: *mut Self) {
        __optional_copy_base_tuple_list_CopyableAny_0::__Cr_dtor_76a60(
            this as *mut __optional_copy_base_tuple_list_CopyableAny_0,
        );
    }
}

impl __optional_move_base_tuple_list_i32_list_i32_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_53495(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_copy_base_tuple_list_i32_list_i32_0::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_d6691(
            this as *mut __optional_copy_base_tuple_list_i32_list_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_fe536(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_copy_base_tuple_list_i32_list_i32_0::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_a81d3(
            this as *mut __optional_copy_base_tuple_list_i32_list_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a378f(this: *mut Self) {
        __optional_copy_base_tuple_list_i32_list_i32_0::__Cr_dtor_cfdec(
            this as *mut __optional_copy_base_tuple_list_i32_list_i32_0,
        );
    }
}

impl __optional_move_base_4f15 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_c80b5(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_copy_base_0b8a::__Cr_ctor_in_place_t_tuple_fff1_ref_1b561(
            this as *mut __optional_copy_base_0b8a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_fcdda(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_copy_base_0b8a::__Cr_ctor_in_place_t_tuple_fff1_ref_b96eb(
            this as *mut __optional_copy_base_0b8a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4f25e(this: *mut Self) {
        __optional_copy_base_0b8a::__Cr_dtor_dff5a(this as *mut __optional_copy_base_0b8a);
    }
}

impl __optional_move_base_6d39 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __optional_copy_base_e828::ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
            this as *mut __optional_copy_base_e828,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6df31(this: *mut Self) {
        __optional_copy_base_e828::__Cr_dtor_fa3f3(this as *mut __optional_copy_base_e828);
    }
}

impl __optional_move_base_68d2 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_8560e(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_copy_base_e3ee::__Cr_ctor_in_place_t_tuple_4b37_ref_83252(
            this as *mut __optional_copy_base_e3ee,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_49d52(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_copy_base_e3ee::__Cr_ctor_in_place_t_tuple_4b37_ref_6dacc(
            this as *mut __optional_copy_base_e3ee,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9bec2(this: *mut Self) {
        __optional_copy_base_e3ee::__Cr_dtor_edef8(this as *mut __optional_copy_base_e3ee);
    }
}

impl __optional_move_base_ef52 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_39e2c(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_copy_base_feda::__Cr_ctor_in_place_t_tuple_7018_ref_b5bbe(
            this as *mut __optional_copy_base_feda,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_3d4ef(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_copy_base_feda::__Cr_ctor_in_place_t_tuple_7018_ref_9b928(
            this as *mut __optional_copy_base_feda,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_05fda(this: *mut Self) {
        __optional_copy_base_feda::__Cr_dtor_740a9(this as *mut __optional_copy_base_feda);
    }
}

impl __optional_move_base_6426 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __optional_copy_base_23fc::ctor_in_place_t_tuple_a178_ref(this as *mut __optional_copy_base_23fc, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d926a(this: *mut Self) {
        __optional_copy_base_23fc::__Cr_dtor_ed959(this as *mut __optional_copy_base_23fc);
    }
}

impl __optional_move_base_c725 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_512a7(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_copy_base_70a9::__Cr_ctor_in_place_t_tuple_5bd2_ref_4099c(
            this as *mut __optional_copy_base_70a9,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_3ba62(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_copy_base_70a9::__Cr_ctor_in_place_t_tuple_5bd2_ref_98f72(
            this as *mut __optional_copy_base_70a9,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6438e(this: *mut Self) {
        __optional_copy_base_70a9::__Cr_dtor_1ca1b(this as *mut __optional_copy_base_70a9);
    }
}

impl __optional_move_base_dc08 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_ed4e2(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_copy_base_32d3::__Cr_ctor_in_place_t_tuple_44cc_ref_2b592(
            this as *mut __optional_copy_base_32d3,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_d21b6(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_copy_base_32d3::__Cr_ctor_in_place_t_tuple_44cc_ref_5bd53(
            this as *mut __optional_copy_base_32d3,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eaa54(this: *mut Self) {
        __optional_copy_base_32d3::__Cr_dtor_423df(this as *mut __optional_copy_base_32d3);
    }
}

impl __optional_move_base_tuple_string_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_526ce(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_copy_base_tuple_string_CopyableAny_0::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_3a040(
            this as *mut __optional_copy_base_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_268fe(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_copy_base_tuple_string_CopyableAny_0::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_889cf(
            this as *mut __optional_copy_base_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_91811(this: *mut Self) {
        __optional_copy_base_tuple_string_CopyableAny_0::__Cr_dtor_4d8dc(
            this as *mut __optional_copy_base_tuple_string_CopyableAny_0,
        );
    }
}

impl __optional_move_base_tuple_string_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_da817(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_string_string,
    ) {
        __optional_copy_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_3d83a(
            this as *mut __optional_copy_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_9a96f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_copy_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_2fe20(
            this as *mut __optional_copy_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_d8448(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_copy_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_976a8(
            this as *mut __optional_copy_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_01afe(this: *mut Self) {
        __optional_copy_base_tuple_string_string_0::__Cr_dtor_63c19(
            this as *mut __optional_copy_base_tuple_string_string_0,
        );
    }
}

impl __optional_move_base_tuple_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_e1de6(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_4edf9(
            this as *mut __optional_copy_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_2b7b7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_c3bad(
            this as *mut __optional_copy_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_48a4f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_da018(
            this as *mut __optional_copy_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c9bc4(this: *mut Self) {
        __optional_copy_base_tuple_string_0::__Cr_dtor_9f768(this as *mut __optional_copy_base_tuple_string_0);
    }
}

impl __optional_move_base_5320 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_20e16(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_copy_base_b640::__Cr_new_in_place_t_tuple_8356_ref_2ba90(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_355fe(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_copy_base_b640::__Cr_new_in_place_t_tuple_8356_ref_52547(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_accc8(this: *mut Self) {
        __optional_copy_base_b640::__Cr_dtor_713d8(this as *mut __optional_copy_base_b640);
    }
}

impl __optional_move_base_tuple_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_08023(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_copy_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_4f027(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_3b2b6(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_copy_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_a6b00(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3ed88(this: *mut Self) {
        __optional_copy_base_tuple_tuple_CopyableAny_0::__Cr_dtor_6810c(
            this as *mut __optional_copy_base_tuple_tuple_CopyableAny_0,
        );
    }
}

impl __optional_move_base_1f8a {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_e79a7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_copy_base_a803::__Cr_ctor_in_place_t_tuple_59d1_ref_8b990(
            this as *mut __optional_copy_base_a803,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_c7db2(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_copy_base_a803::__Cr_ctor_in_place_t_tuple_59d1_ref_53bc4(
            this as *mut __optional_copy_base_a803,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25c08(this: *mut Self) {
        __optional_copy_base_a803::__Cr_dtor_36441(this as *mut __optional_copy_base_a803);
    }
}

impl __optional_move_base_0cf0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_a73cd(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_copy_base_fe81::__Cr_ctor_in_place_t_tuple_d73d_ref_f4b2f(
            this as *mut __optional_copy_base_fe81,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_294bf(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_copy_base_fe81::__Cr_ctor_in_place_t_tuple_d73d_ref_0da23(
            this as *mut __optional_copy_base_fe81,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43412(this: *mut Self) {
        __optional_copy_base_fe81::__Cr_dtor_eceb7(this as *mut __optional_copy_base_fe81);
    }
}

impl __optional_move_base_tuple_vector_i32_i32_0 {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_vector_i32_i32_ref(p1: in_place_t, p2: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __optional_copy_base_tuple_vector_i32_i32_0::new_in_place_t_tuple_vector_i32_i32_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_36fda(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_vector_i32_i32,
    ) {
        __optional_copy_base_tuple_vector_i32_i32_0::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_6ab89(
            this as *mut __optional_copy_base_tuple_vector_i32_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_628be(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_vector_i32_i32,
    ) {
        __optional_copy_base_tuple_vector_i32_i32_0::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_c1d1b(
            this as *mut __optional_copy_base_tuple_vector_i32_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7d917(this: *mut Self) {
        __optional_copy_base_tuple_vector_i32_i32_0::__Cr_dtor_1fd48(
            this as *mut __optional_copy_base_tuple_vector_i32_i32_0,
        );
    }
}

impl __optional_move_base_ba1d {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_c33cc(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_copy_base_73cb::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_527af(
            this as *mut __optional_copy_base_73cb,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_875b0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_copy_base_73cb::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4c18f(
            this as *mut __optional_copy_base_73cb,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2abbc(this: *mut Self) {
        __optional_copy_base_73cb::__Cr_dtor_346be(this as *mut __optional_copy_base_73cb);
    }
}

impl __optional_move_base_e903 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_ee41b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_copy_base_ce78::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_ee9a4(
            this as *mut __optional_copy_base_ce78,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_94012(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_copy_base_ce78::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_d5502(
            this as *mut __optional_copy_base_ce78,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4eb20(this: *mut Self) {
        __optional_copy_base_ce78::__Cr_dtor_52684(this as *mut __optional_copy_base_ce78);
    }
}

impl __optional_move_base_6f69 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_856c3(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_copy_base_7713::__Cr_ctor_in_place_t_variant_d3fa_ref_9d440(
            this as *mut __optional_copy_base_7713,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_47539(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_copy_base_7713::__Cr_ctor_in_place_t_variant_d3fa_ref_09ac3(
            this as *mut __optional_copy_base_7713,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9c4fe(this: *mut Self) {
        __optional_copy_base_7713::__Cr_dtor_8c286(this as *mut __optional_copy_base_7713);
    }
}

impl __optional_move_base_0988 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_501c9(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_copy_base_1867::__Cr_ctor_in_place_t_variant_e1d0_ref_adb19(
            this as *mut __optional_copy_base_1867,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_5de30(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_copy_base_1867::__Cr_ctor_in_place_t_variant_e1d0_ref_3453f(
            this as *mut __optional_copy_base_1867,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f8b96(this: *mut Self) {
        __optional_copy_base_1867::__Cr_dtor_603e0(this as *mut __optional_copy_base_1867);
    }
}

impl __optional_move_base_d603 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_e82df(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_copy_base_cc07::__Cr_ctor_in_place_t_variant_00fe_ref_0bb52(
            this as *mut __optional_copy_base_cc07,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_62780(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_copy_base_cc07::__Cr_ctor_in_place_t_variant_00fe_ref_41f77(
            this as *mut __optional_copy_base_cc07,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4c64c(this: *mut Self) {
        __optional_copy_base_cc07::__Cr_dtor_7585a(this as *mut __optional_copy_base_cc07);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_b664 {
    pub base: __optional_copy_base_215b,
}

impl __optional_move_base_b664 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_cc01d(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_copy_base_215b::__Cr_ctor_in_place_t_variant_37e9_ref_d6616(
            this as *mut __optional_copy_base_215b,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_607c9(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_copy_base_215b::__Cr_ctor_in_place_t_variant_37e9_ref_733bb(
            this as *mut __optional_copy_base_215b,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __optional_copy_base_215b::dtor(this as *mut __optional_copy_base_215b); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_215b::new() } }
}

impl __optional_move_base_vector_string_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a7fc6(this: *mut Self) {
        __optional_copy_base_vector_string_0::__Cr_dtor_3cc7f(this as *mut __optional_copy_base_vector_string_0);
    }
}

impl __optional_move_base_vector_u8_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_8e4a9(this: *mut Self, p1: in_place_t, p2: *const vector_JsType) {
        __optional_copy_base_vector_u8_0::__Cr_ctor_in_place_t_vector_u8_ref_d4826(
            this as *mut __optional_copy_base_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_31755(this: *mut Self, p1: in_place_t, p2: *mut vector_JsType) {
        __optional_copy_base_vector_u8_0::__Cr_ctor_in_place_t_vector_u8_ref_70773(
            this as *mut __optional_copy_base_vector_u8_0,
            p1,
            p2,
        );
    }
}

impl __optional_move_base_IsolateWrapper_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_79722(this: *mut Self) {
        __optional_copy_base_IsolateWrapper_0::__Cr_dtor_415d5(this as *mut __optional_copy_base_IsolateWrapper_0);
    }
}

impl __optional_move_base_Ptr_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_ef054(this: *mut Self) {
        __optional_copy_base_Ptr_0::__Cr_dtor_6bfe3(this as *mut __optional_copy_base_Ptr_0);
    }
}

impl __optional_move_base_HandleScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_108af(this: *mut Self) {
        __optional_copy_base_HandleScope_0::__Cr_dtor_92f33(this as *mut __optional_copy_base_HandleScope_0);
    }
}

impl __optional_move_base_PersistentHandlesScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_3c38d(this: *mut Self) {
        __optional_copy_base_PersistentHandlesScope_0::__Cr_dtor_cd1e5(
            this as *mut __optional_copy_base_PersistentHandlesScope_0,
        );
    }
}

impl __optional_move_base_ZoneVector_CopyAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_5698f(this: *mut Self) {
        __optional_copy_base_ZoneVector_CopyAssignable_0::__Cr_dtor_b2ce5(
            this as *mut __optional_copy_base_ZoneVector_CopyAssignable_0,
        );
    }
}

impl __optional_move_base_ZoneVector_MoveAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_611c9(this: *mut Self) {
        __optional_copy_base_ZoneVector_MoveAssignable_0::__Cr_dtor_51391(
            this as *mut __optional_copy_base_ZoneVector_MoveAssignable_0,
        );
    }
}

impl __optional_move_base_ZoneVector_NotAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e8ae9(this: *mut Self) {
        __optional_copy_base_ZoneVector_NotAssignable_0::__Cr_dtor_ff03d(
            this as *mut __optional_copy_base_ZoneVector_NotAssignable_0,
        );
    }
}

impl __optional_move_base_ef49 {
    #[inline]
    pub unsafe fn __Cr_dtor_7c20e(this: *mut Self) {
        __optional_copy_base_7740::__Cr_dtor_3c78b(this as *mut __optional_copy_base_7740);
    }
}

impl __optional_move_base_9708 {
    #[inline]
    pub unsafe fn __Cr_dtor_adb66(this: *mut Self) {
        __optional_copy_base_52dd::__Cr_dtor_ceb90(this as *mut __optional_copy_base_52dd);
    }
}

impl __optional_move_base_ce21 {
    #[inline]
    pub unsafe fn __Cr_dtor_f8531(this: *mut Self) {
        __optional_copy_base_8c96::__Cr_dtor_2ad58(this as *mut __optional_copy_base_8c96);
    }
}

impl __optional_move_base_5184 {
    #[inline]
    pub unsafe fn __Cr_dtor_caa17(this: *mut Self) {
        __optional_copy_base_c278::__Cr_dtor_e7b1d(this as *mut __optional_copy_base_c278);
    }
}

impl __optional_move_base_d134 {
    #[inline]
    pub unsafe fn __Cr_dtor_b9c8f(this: *mut Self) {
        __optional_copy_base_0771::__Cr_dtor_c8bb5(this as *mut __optional_copy_base_0771);
    }
}

impl __optional_move_base_d23c {
    #[inline]
    pub unsafe fn __Cr_dtor_1ef22(this: *mut Self) {
        __optional_copy_base_7cef::__Cr_dtor_ce452(this as *mut __optional_copy_base_7cef);
    }
}

impl __optional_move_base_ed0a {
    #[inline]
    pub unsafe fn __Cr_dtor_aa366(this: *mut Self) {
        __optional_copy_base_e86d::__Cr_dtor_b33d7(this as *mut __optional_copy_base_e86d);
    }
}

impl __optional_move_base_450b {
    #[inline]
    pub unsafe fn __Cr_dtor_9518d(this: *mut Self) {
        __optional_copy_base_3c76::__Cr_dtor_a329c(this as *mut __optional_copy_base_3c76);
    }
}

impl __optional_move_base_a36b {
    #[inline]
    pub unsafe fn __Cr_dtor_6a72e(this: *mut Self) {
        __optional_copy_base_6a1d::__Cr_dtor_7c16c(this as *mut __optional_copy_base_6a1d);
    }
}

impl __optional_move_base_033c {
    #[inline]
    pub unsafe fn __Cr_dtor_d8dcd(this: *mut Self) {
        __optional_copy_base_ddce::__Cr_dtor_4f932(this as *mut __optional_copy_base_ddce);
    }
}

impl __optional_move_base_e83e {
    #[inline]
    pub unsafe fn __Cr_dtor_1792e(this: *mut Self) {
        __optional_copy_base_e144::__Cr_dtor_e3d7b(this as *mut __optional_copy_base_e144);
    }
}

impl __optional_move_base_47c2 {
    #[inline]
    pub unsafe fn __Cr_dtor_9417c(this: *mut Self) {
        __optional_copy_base_fc64::__Cr_dtor_58609(this as *mut __optional_copy_base_fc64);
    }
}

impl __optional_move_base_05eb {
    #[inline]
    pub unsafe fn __Cr_dtor_2d61d(this: *mut Self) {
        __optional_copy_base_216e::__Cr_dtor_43c13(this as *mut __optional_copy_base_216e);
    }
}

impl __optional_move_base_4ef6 {
    #[inline]
    pub unsafe fn __Cr_dtor_3bd3c(this: *mut Self) {
        __optional_copy_base_4d1c::__Cr_dtor_fdce2(this as *mut __optional_copy_base_4d1c);
    }
}

impl __optional_move_base_CodeSpaceWriteScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_13084(this: *mut Self) {
        __optional_copy_base_CodeSpaceWriteScope_0::__Cr_dtor_093ce(
            this as *mut __optional_copy_base_CodeSpaceWriteScope_0,
        );
    }
}

impl __optional_move_base_DictionaryEntry_vector_u8_0 {
    #[inline]
    pub unsafe fn ctor___optional_move_base_DictionaryEntry_vector_u8_0_ref(this: *mut Self, p1: *const Self) {
        __optional_copy_base_DictionaryEntry_vector_u8_0::ctor___optional_copy_base_DictionaryEntry_vector_u8_0_ref(
            this as *mut __optional_copy_base_DictionaryEntry_vector_u8_0,
            p1 as *const __optional_copy_base_DictionaryEntry_vector_u8_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_754c9<Span<IRObject>> {
    #[inline]
    pub unsafe fn new_in_place_t_vector_IRObject_ref(p1: in_place_t, p2: *const vector_IRObject) -> Self {
        Self { base: __optional_move_base_Span_const_IRObject_1::new_in_place_t_vector_IRObject_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<bool> {
    #[inline]
    pub unsafe fn new_in_place_t___bit_reference_vector_bool_1_ref(
        p1: in_place_t,
        p2: __bit_reference<vector_bool>,
    ) -> Self {
        Self { base: __optional_move_base_bool_1::new_in_place_t___bit_reference_vector_bool_1_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CopyableAny, __optional_move_base_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_2fdb7(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_move_base_CopyableAny_0::__Cr_new_in_place_t_CopyableAny_ref_d2835(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_58224(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self {
            base: __optional_move_base_CopyableAny_0::__Cr_new_in_place_t_CopyableAny_ref_a9cd6(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_acc20(this: *mut Self) {
        __optional_move_base_CopyableAny_0::__Cr_dtor_7bd15(this as *mut __optional_move_base_CopyableAny_0);
    }
}

impl __optional_copy_assign_base_DictionaryEntry_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_DictionaryEntry_string_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __optional_move_base_DictionaryEntry_string_0::ctor_in_place_t_DictionaryEntry_string_ref(
            this as *mut __optional_move_base_DictionaryEntry_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3e94b(this: *mut Self) {
        __optional_move_base_DictionaryEntry_string_0::__Cr_dtor_a2f2a(
            this as *mut __optional_move_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_DictionaryEntry_str_dd1fe(this: *mut Self, p1: *const Self) {
        __optional_move_base_DictionaryEntry_string_0::__Cr_ctor___optional_move_base_DictionaryEntry_string_0_r_25c15(
            this as *mut __optional_move_base_DictionaryEntry_string_0,
            p1 as *const __optional_move_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_DictionaryEntry_str_af8de(this: *mut Self, p1: *mut Self) {
        __optional_move_base_DictionaryEntry_string_0::__Cr_ctor___optional_move_base_DictionaryEntry_string_0_r_fb948(
            this as *mut __optional_move_base_DictionaryEntry_string_0,
            p1 as *mut __optional_move_base_DictionaryEntry_string_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ab48f(this: *mut Self) {
        __optional_move_base_Input_0::__Cr_dtor_db41d(this as *mut __optional_move_base_Input_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_b89ae(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_move_base_ASTNode_0::__Cr_ctor_in_place_t_ASTNode_ref_ea4ce(
            this as *mut __optional_move_base_ASTNode_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_40e6a(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __optional_move_base_ASTNode_0::__Cr_ctor_in_place_t_ASTNode_ref_f19c4(
            this as *mut __optional_move_base_ASTNode_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_af813(this: *mut Self) {
        __optional_move_base_ASTNode_0::__Cr_dtor_d3be8(this as *mut __optional_move_base_ASTNode_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_ASTNode_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_ASTNode_0::ctor___optional_move_base_ASTNode_0_ref(
            this as *mut __optional_move_base_ASTNode_0,
            p1 as *mut __optional_move_base_ASTNode_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<IRObject, __optional_move_base_IRObject_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_IRObject_ref(this: *mut Self, p1: in_place_t, p2: *mut IRObject) {
        __optional_move_base_IRObject_0::ctor_in_place_t_IRObject_ref(
            this as *mut __optional_move_base_IRObject_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48faf(this: *mut Self) {
        __optional_move_base_IRObject_0::__Cr_dtor_b596f(this as *mut __optional_move_base_IRObject_0);
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_ae08d {
    #[inline]
    pub unsafe fn __Cr_dtor_483b0(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_aeb64::__Cr_dtor_814f2(
            this as *mut __Cr___optional_move_base_function_fn_0_aeb64,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_85fc1(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_aeb64::__Cr_ctor___optional_move_base_function_fn_0_ref_e9b2c(
            this as *mut __Cr___optional_move_base_function_fn_0_aeb64,
            p1 as *const __Cr___optional_move_base_function_fn_0_aeb64,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1f541(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_aeb64::__Cr_ctor___optional_move_base_function_fn_0_ref_7d9f2(
            this as *mut __Cr___optional_move_base_function_fn_0_aeb64,
            p1 as *mut __Cr___optional_move_base_function_fn_0_aeb64,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_4d34e {
    #[inline]
    pub unsafe fn __Cr_dtor_3389a(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_d61fb::__Cr_dtor_6c9fd(
            this as *mut __Cr___optional_move_base_function_fn_0_d61fb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_cc384(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_d61fb::__Cr_ctor___optional_move_base_function_fn_0_ref_23f25(
            this as *mut __Cr___optional_move_base_function_fn_0_d61fb,
            p1 as *const __Cr___optional_move_base_function_fn_0_d61fb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1659d(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_d61fb::__Cr_ctor___optional_move_base_function_fn_0_ref_8e95d(
            this as *mut __Cr___optional_move_base_function_fn_0_d61fb,
            p1 as *mut __Cr___optional_move_base_function_fn_0_d61fb,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_16899 {
    #[inline]
    pub unsafe fn __Cr_dtor_2ef3f(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_05980::__Cr_dtor_af202(
            this as *mut __Cr___optional_move_base_function_fn_0_05980,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_4c0a1(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_05980::__Cr_ctor___optional_move_base_function_fn_0_ref_6f6d2(
            this as *mut __Cr___optional_move_base_function_fn_0_05980,
            p1 as *const __Cr___optional_move_base_function_fn_0_05980,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_64c5f(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_05980::__Cr_ctor___optional_move_base_function_fn_0_ref_c844a(
            this as *mut __Cr___optional_move_base_function_fn_0_05980,
            p1 as *mut __Cr___optional_move_base_function_fn_0_05980,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_14fa7 {
    #[inline]
    pub unsafe fn __Cr_dtor_9f3e0(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_05c26::__Cr_dtor_2edf2(
            this as *mut __Cr___optional_move_base_function_fn_0_05c26,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_abdab(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_05c26::__Cr_ctor___optional_move_base_function_fn_0_ref_2bf69(
            this as *mut __Cr___optional_move_base_function_fn_0_05c26,
            p1 as *const __Cr___optional_move_base_function_fn_0_05c26,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_e0b96(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_05c26::__Cr_ctor___optional_move_base_function_fn_0_ref_8d986(
            this as *mut __Cr___optional_move_base_function_fn_0_05c26,
            p1 as *mut __Cr___optional_move_base_function_fn_0_05c26,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_73c8a {
    #[inline]
    pub unsafe fn __Cr_dtor_b8410(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_041b3::__Cr_dtor_58ecc(
            this as *mut __Cr___optional_move_base_function_fn_0_041b3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_6bc94(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_041b3::__Cr_ctor___optional_move_base_function_fn_0_ref_2d025(
            this as *mut __Cr___optional_move_base_function_fn_0_041b3,
            p1 as *const __Cr___optional_move_base_function_fn_0_041b3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c0981(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_041b3::__Cr_ctor___optional_move_base_function_fn_0_ref_f8997(
            this as *mut __Cr___optional_move_base_function_fn_0_041b3,
            p1 as *mut __Cr___optional_move_base_function_fn_0_041b3,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_c8f16 {
    #[inline]
    pub unsafe fn __Cr_dtor_f3441(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_dtor_88cd2(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5f313(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_dtor_0cc62(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_3f479(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_ctor___optional_move_base_function_fn_0_ref_ec6aa(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
            p1 as *const __Cr___optional_move_base_function_fn_0_59743,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_cf866(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_ctor___optional_move_base_function_fn_0_ref_f08fa(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
            p1 as *const __Cr___optional_move_base_function_fn_0_59743,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_181ae(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_ctor___optional_move_base_function_fn_0_ref_9ae05(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
            p1 as *mut __Cr___optional_move_base_function_fn_0_59743,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_52ab2(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_59743::__Cr_ctor___optional_move_base_function_fn_0_ref_9a3cd(
            this as *mut __Cr___optional_move_base_function_fn_0_59743,
            p1 as *mut __Cr___optional_move_base_function_fn_0_59743,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_7faa4 {
    #[inline]
    pub unsafe fn __Cr_dtor_6bf2c(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5708a::__Cr_dtor_5fb54(
            this as *mut __Cr___optional_move_base_function_fn_0_5708a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c4416(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_5708a::__Cr_ctor___optional_move_base_function_fn_0_ref_43e2e(
            this as *mut __Cr___optional_move_base_function_fn_0_5708a,
            p1 as *const __Cr___optional_move_base_function_fn_0_5708a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_0f1cb(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5708a::__Cr_ctor___optional_move_base_function_fn_0_ref_ee258(
            this as *mut __Cr___optional_move_base_function_fn_0_5708a,
            p1 as *mut __Cr___optional_move_base_function_fn_0_5708a,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_91c0d {
    #[inline]
    pub unsafe fn __Cr_dtor_a6ecd(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_61f0d::__Cr_dtor_794c1(
            this as *mut __Cr___optional_move_base_function_fn_0_61f0d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1ce05(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_61f0d::__Cr_ctor___optional_move_base_function_fn_0_ref_26d30(
            this as *mut __Cr___optional_move_base_function_fn_0_61f0d,
            p1 as *const __Cr___optional_move_base_function_fn_0_61f0d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_097d2(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_61f0d::__Cr_ctor___optional_move_base_function_fn_0_ref_fb230(
            this as *mut __Cr___optional_move_base_function_fn_0_61f0d,
            p1 as *mut __Cr___optional_move_base_function_fn_0_61f0d,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_dc125 {
    #[inline]
    pub unsafe fn __Cr_dtor_5d137(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_4254d::__Cr_dtor_0fc2d(
            this as *mut __Cr___optional_move_base_function_fn_0_4254d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_fd8c6(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_4254d::__Cr_ctor___optional_move_base_function_fn_0_ref_2e995(
            this as *mut __Cr___optional_move_base_function_fn_0_4254d,
            p1 as *const __Cr___optional_move_base_function_fn_0_4254d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_30978(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_4254d::__Cr_ctor___optional_move_base_function_fn_0_ref_aae51(
            this as *mut __Cr___optional_move_base_function_fn_0_4254d,
            p1 as *mut __Cr___optional_move_base_function_fn_0_4254d,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_aeb3a {
    #[inline]
    pub unsafe fn __Cr_dtor_4d120(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_8f57a::__Cr_dtor_54739(
            this as *mut __Cr___optional_move_base_function_fn_0_8f57a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_55bb6(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_8f57a::__Cr_ctor___optional_move_base_function_fn_0_ref_ad69c(
            this as *mut __Cr___optional_move_base_function_fn_0_8f57a,
            p1 as *const __Cr___optional_move_base_function_fn_0_8f57a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_bde21(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_8f57a::__Cr_ctor___optional_move_base_function_fn_0_ref_1af3d(
            this as *mut __Cr___optional_move_base_function_fn_0_8f57a,
            p1 as *mut __Cr___optional_move_base_function_fn_0_8f57a,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_9535a {
    #[inline]
    pub unsafe fn __Cr_dtor_3c991(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_daac4::__Cr_dtor_5e766(
            this as *mut __Cr___optional_move_base_function_fn_0_daac4,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c7262(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_daac4::__Cr_ctor___optional_move_base_function_fn_0_ref_94794(
            this as *mut __Cr___optional_move_base_function_fn_0_daac4,
            p1 as *const __Cr___optional_move_base_function_fn_0_daac4,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_54a6f(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_daac4::__Cr_ctor___optional_move_base_function_fn_0_ref_b8d13(
            this as *mut __Cr___optional_move_base_function_fn_0_daac4,
            p1 as *mut __Cr___optional_move_base_function_fn_0_daac4,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_aa552 {
    #[inline]
    pub unsafe fn __Cr_dtor_4be67(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_c7c1e::__Cr_dtor_634e6(
            this as *mut __Cr___optional_move_base_function_fn_0_c7c1e,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_60591(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_c7c1e::__Cr_ctor___optional_move_base_function_fn_0_ref_9a658(
            this as *mut __Cr___optional_move_base_function_fn_0_c7c1e,
            p1 as *const __Cr___optional_move_base_function_fn_0_c7c1e,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_3ab36(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_c7c1e::__Cr_ctor___optional_move_base_function_fn_0_ref_b4232(
            this as *mut __Cr___optional_move_base_function_fn_0_c7c1e,
            p1 as *mut __Cr___optional_move_base_function_fn_0_c7c1e,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_3f3b3 {
    #[inline]
    pub unsafe fn __Cr_dtor_11c65(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_3b50f::__Cr_dtor_dc6a1(
            this as *mut __Cr___optional_move_base_function_fn_0_3b50f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_b7571(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_3b50f::__Cr_ctor___optional_move_base_function_fn_0_ref_1c2db(
            this as *mut __Cr___optional_move_base_function_fn_0_3b50f,
            p1 as *const __Cr___optional_move_base_function_fn_0_3b50f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_d9a37(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_3b50f::__Cr_ctor___optional_move_base_function_fn_0_ref_8c647(
            this as *mut __Cr___optional_move_base_function_fn_0_3b50f,
            p1 as *mut __Cr___optional_move_base_function_fn_0_3b50f,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_91ed4 {
    #[inline]
    pub unsafe fn __Cr_dtor_ba32e(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5dff5::__Cr_dtor_40758(
            this as *mut __Cr___optional_move_base_function_fn_0_5dff5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_ee6a9(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_5dff5::__Cr_ctor___optional_move_base_function_fn_0_ref_1211c(
            this as *mut __Cr___optional_move_base_function_fn_0_5dff5,
            p1 as *const __Cr___optional_move_base_function_fn_0_5dff5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_bef83(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5dff5::__Cr_ctor___optional_move_base_function_fn_0_ref_b8e30(
            this as *mut __Cr___optional_move_base_function_fn_0_5dff5,
            p1 as *mut __Cr___optional_move_base_function_fn_0_5dff5,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_8c910 {
    #[inline]
    pub unsafe fn __Cr_dtor_a16af(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_02ecb::__Cr_dtor_149c3(
            this as *mut __Cr___optional_move_base_function_fn_0_02ecb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_ca946(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_02ecb::__Cr_ctor___optional_move_base_function_fn_0_ref_154d4(
            this as *mut __Cr___optional_move_base_function_fn_0_02ecb,
            p1 as *const __Cr___optional_move_base_function_fn_0_02ecb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_11546(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_02ecb::__Cr_ctor___optional_move_base_function_fn_0_ref_a040f(
            this as *mut __Cr___optional_move_base_function_fn_0_02ecb,
            p1 as *mut __Cr___optional_move_base_function_fn_0_02ecb,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_15918 {
    #[inline]
    pub unsafe fn __Cr_dtor_1cb54(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_af260::__Cr_dtor_4e22e(
            this as *mut __Cr___optional_move_base_function_fn_0_af260,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_6d201(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_af260::__Cr_ctor___optional_move_base_function_fn_0_ref_dab87(
            this as *mut __Cr___optional_move_base_function_fn_0_af260,
            p1 as *const __Cr___optional_move_base_function_fn_0_af260,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_a6488(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_af260::__Cr_ctor___optional_move_base_function_fn_0_ref_d582c(
            this as *mut __Cr___optional_move_base_function_fn_0_af260,
            p1 as *mut __Cr___optional_move_base_function_fn_0_af260,
        );
    }
}

impl __Cr___optional_copy_assign_base_function_fn_0_434d5 {
    #[inline]
    pub unsafe fn __Cr_dtor_aba73(this: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5ce75::__Cr_dtor_6d949(
            this as *mut __Cr___optional_move_base_function_fn_0_5ce75,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_f21bc(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_base_function_fn_0_5ce75::__Cr_ctor___optional_move_base_function_fn_0_ref_ab540(
            this as *mut __Cr___optional_move_base_function_fn_0_5ce75,
            p1 as *const __Cr___optional_move_base_function_fn_0_5ce75,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_copy_assign_base_function_fn_0_ref_fed3b(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_function_fn_0_5ce75::__Cr_ctor___optional_move_base_function_fn_0_ref_42e2d(
            this as *mut __Cr___optional_move_base_function_fn_0_5ce75,
            p1 as *mut __Cr___optional_move_base_function_fn_0_5ce75,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<list_CopyableAny, __optional_move_base_list_CopyableAny_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, p2: *mut list_CopyableAny) {
        __optional_move_base_list_CopyableAny_0::ctor_in_place_t_list_CopyableAny_ref(
            this as *mut __optional_move_base_list_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_69a26(this: *mut Self) {
        __optional_move_base_list_CopyableAny_0::__Cr_dtor_e4fc7(this as *mut __optional_move_base_list_CopyableAny_0);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        list_ElementOfImplCorpusType,
        __optional_move_base_list_ElementOfImplCorpusType_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_ElementOfImplCorpusType,
    ) {
        __optional_move_base_list_ElementOfImplCorpusType_0::ctor_in_place_t_list_ElementOfImplCorpusType_ref(
            this as *mut __optional_move_base_list_ElementOfImplCorpusType_0,
            p1,
            p2,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<list_i32, __optional_move_base_list_i32_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_i32_ref(this: *mut Self, p1: in_place_t, p2: *mut list_i32) {
        __optional_move_base_list_i32_0::ctor_in_place_t_list_i32_ref(
            this as *mut __optional_move_base_list_i32_0,
            p1,
            p2,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<list_6dd3, __optional_move_base_193f> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_6dd3_ref(this: *mut Self, p1: in_place_t, p2: *mut list_6dd3) {
        __optional_move_base_193f::ctor_in_place_t_list_6dd3_ref(this as *mut __optional_move_base_193f, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e66b5(this: *mut Self) {
        __optional_move_base_193f::__Cr_dtor_73383(this as *mut __optional_move_base_193f);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        list_tuple_string_CopyableAny,
        __optional_move_base_list_tuple_string_CopyableAny_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_tuple_string_CopyableAny,
    ) {
        __optional_move_base_list_tuple_string_CopyableAny_0::ctor_in_place_t_list_tuple_string_CopyableAny_ref(
            this as *mut __optional_move_base_list_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e1a95(this: *mut Self) {
        __optional_move_base_list_tuple_string_CopyableAny_0::__Cr_dtor_22634(
            this as *mut __optional_move_base_list_tuple_string_CopyableAny_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<list_c7b7, __optional_move_base_a676> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_c7b7_ref(this: *mut Self, p1: in_place_t, p2: *mut list_c7b7) {
        __optional_move_base_a676::ctor_in_place_t_list_c7b7_ref(this as *mut __optional_move_base_a676, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eb7fd(this: *mut Self) {
        __optional_move_base_a676::__Cr_dtor_8b9bc(this as *mut __optional_move_base_a676);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<list_24c3, __optional_move_base_7014> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_691a8(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_move_base_7014::__Cr_ctor_in_place_t_list_24c3_ref_ae23a(
            this as *mut __optional_move_base_7014,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_d1964(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __optional_move_base_7014::__Cr_ctor_in_place_t_list_24c3_ref_0edce(
            this as *mut __optional_move_base_7014,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d1947(this: *mut Self) {
        __optional_move_base_7014::__Cr_dtor_8c296(this as *mut __optional_move_base_7014);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_CopyableAny_7dda, __optional_move_base_20a9> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_7c257(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_move_base_20a9::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_97615(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_46f8e(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self {
            base: __optional_move_base_20a9::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_0a16e(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c6686(this: *mut Self) {
        __optional_move_base_20a9::__Cr_dtor_6ca40(this as *mut __optional_move_base_20a9);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_CopyableAny_aefe, __optional_move_base_5ba3> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_0814d(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_move_base_5ba3::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_89568(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_229c7(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self {
            base: __optional_move_base_5ba3::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_3a1c8(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a38f6(this: *mut Self) {
        __optional_move_base_5ba3::__Cr_dtor_99986(this as *mut __optional_move_base_5ba3);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        tuple_CopyableAny_CopyableAny,
        __optional_move_base_tuple_CopyableAny_CopyableAny_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_946b6(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_move_base_tuple_CopyableAny_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_82382(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_4a139(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { base: __optional_move_base_tuple_CopyableAny_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_d6813(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_51e36(this: *mut Self) {
        __optional_move_base_tuple_CopyableAny_CopyableAny_0::__Cr_dtor_beccb(
            this as *mut __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        );
    }
}

impl __optional_copy_assign_base_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_c3049(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_move_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_11c86(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_de780(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_move_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_a9faa(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0971d(this: *mut Self) {
        __optional_move_base_tuple_CopyableAny_0::__Cr_dtor_78de4(
            this as *mut __optional_move_base_tuple_CopyableAny_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_b38f, __optional_move_base_df00> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_34234(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_move_base_df00::__Cr_new_in_place_t_tuple_b38f_ref_2e407(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_d5d2f(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self {
            base: __optional_move_base_df00::__Cr_new_in_place_t_tuple_b38f_ref_f46d6(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4b428(this: *mut Self) {
        __optional_move_base_df00::__Cr_dtor_757f8(this as *mut __optional_move_base_df00);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_1705, __optional_move_base_b5c6> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_c17a5(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_move_base_b5c6::__Cr_new_in_place_t_tuple_1705_ref_ef531(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_54b5d(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self {
            base: __optional_move_base_b5c6::__Cr_new_in_place_t_tuple_1705_ref_2403b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ecc9e(this: *mut Self) {
        __optional_move_base_b5c6::__Cr_dtor_a7a06(this as *mut __optional_move_base_b5c6);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_c20e, __optional_move_base_0b0c> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_20750(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_move_base_0b0c::__Cr_new_in_place_t_tuple_c20e_ref_4a66d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_d1e98(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self {
            base: __optional_move_base_0b0c::__Cr_new_in_place_t_tuple_c20e_ref_8a5a4(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2fc21(this: *mut Self) {
        __optional_move_base_0b0c::__Cr_dtor_b2db7(this as *mut __optional_move_base_0b0c);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_5abf, __optional_move_base_97d7> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_83597(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_move_base_97d7::__Cr_new_in_place_t_tuple_5abf_ref_88b90(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_05fc1(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self {
            base: __optional_move_base_97d7::__Cr_new_in_place_t_tuple_5abf_ref_00c48(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a9dd8(this: *mut Self) {
        __optional_move_base_97d7::__Cr_dtor_3d83a(this as *mut __optional_move_base_97d7);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_8723, __optional_move_base_c03d> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_e0bac(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_move_base_c03d::__Cr_ctor_in_place_t_tuple_8723_ref_8c842(
            this as *mut __optional_move_base_c03d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_fe259(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __optional_move_base_c03d::__Cr_ctor_in_place_t_tuple_8723_ref_5b516(
            this as *mut __optional_move_base_c03d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_859b0(this: *mut Self) {
        __optional_move_base_c03d::__Cr_dtor_01af8(this as *mut __optional_move_base_c03d);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_292b, __optional_move_base_df65> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_78c78(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_move_base_df65::__Cr_new_in_place_t_tuple_292b_ref_cab44(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_0e62e(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self {
            base: __optional_move_base_df65::__Cr_new_in_place_t_tuple_292b_ref_aab3b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cf0e1(this: *mut Self) {
        __optional_move_base_df65::__Cr_dtor_5500a(this as *mut __optional_move_base_df65);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_7ee3f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_move_base_5783::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_03006(
            this as *mut __optional_move_base_5783,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_d1f23(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __optional_move_base_5783::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_08110(
            this as *mut __optional_move_base_5783,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1ec46(this: *mut Self) {
        __optional_move_base_5783::__Cr_dtor_d29da(this as *mut __optional_move_base_5783);
    }
}

impl
    __Cr___optional_copy_assign_base_bbc01<
        tuple_i32_i32_vector_u8_bool,
        __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
    >
{
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: __optional_move_base_tuple_i32_i32_vector_u8_bool_0::new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_dc523(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_move_base_tuple_i32_i32_vector_u8_bool_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_32426(this as *mut __optional_move_base_tuple_i32_i32_vector_u8_bool_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_4b05f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __optional_move_base_tuple_i32_i32_vector_u8_bool_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_b5a24(this as *mut __optional_move_base_tuple_i32_i32_vector_u8_bool_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_720f6(this: *mut Self) {
        __optional_move_base_tuple_i32_i32_vector_u8_bool_0::__Cr_dtor_b48ae(
            this as *mut __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0> {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_ref(p1: in_place_t, p2: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __optional_move_base_tuple_i32_i32_vector_u8_0::new_in_place_t_tuple_i32_i32_vector_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_782ba(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8,
    ) {
        __optional_move_base_tuple_i32_i32_vector_u8_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_ce1bc(
            this as *mut __optional_move_base_tuple_i32_i32_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_59585(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8,
    ) {
        __optional_move_base_tuple_i32_i32_vector_u8_0::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_0d240(
            this as *mut __optional_move_base_tuple_i32_i32_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_09cdf(this: *mut Self) {
        __optional_move_base_tuple_i32_i32_vector_u8_0::__Cr_dtor_e9b0d(
            this as *mut __optional_move_base_tuple_i32_i32_vector_u8_0,
        );
    }
}

impl __optional_copy_assign_base_tuple_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __optional_move_base_tuple_list_CopyableAny_0::ctor_in_place_t_tuple_list_CopyableAny_ref(
            this as *mut __optional_move_base_tuple_list_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ebcc2(this: *mut Self) {
        __optional_move_base_tuple_list_CopyableAny_0::__Cr_dtor_0054b(
            this as *mut __optional_move_base_tuple_list_CopyableAny_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_d6f0d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_move_base_tuple_list_i32_list_i32_0::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_53495(
            this as *mut __optional_move_base_tuple_list_i32_list_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_4ad3a(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __optional_move_base_tuple_list_i32_list_i32_0::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_fe536(
            this as *mut __optional_move_base_tuple_list_i32_list_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7c8fe(this: *mut Self) {
        __optional_move_base_tuple_list_i32_list_i32_0::__Cr_dtor_a378f(
            this as *mut __optional_move_base_tuple_list_i32_list_i32_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_fff1, __optional_move_base_4f15> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_5b2aa(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_move_base_4f15::__Cr_ctor_in_place_t_tuple_fff1_ref_fcdda(
            this as *mut __optional_move_base_4f15,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_3411c(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __optional_move_base_4f15::__Cr_ctor_in_place_t_tuple_fff1_ref_c80b5(
            this as *mut __optional_move_base_4f15,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0b8ef(this: *mut Self) {
        __optional_move_base_4f15::__Cr_dtor_4f25e(this as *mut __optional_move_base_4f15);
    }
}

impl __optional_copy_assign_base_7178 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __optional_move_base_6d39::ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
            this as *mut __optional_move_base_6d39,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_eec6a(this: *mut Self) {
        __optional_move_base_6d39::__Cr_dtor_6df31(this as *mut __optional_move_base_6d39);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_4b37, __optional_move_base_68d2> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_5e933(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_move_base_68d2::__Cr_ctor_in_place_t_tuple_4b37_ref_8560e(
            this as *mut __optional_move_base_68d2,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_f0487(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __optional_move_base_68d2::__Cr_ctor_in_place_t_tuple_4b37_ref_49d52(
            this as *mut __optional_move_base_68d2,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f82ec(this: *mut Self) {
        __optional_move_base_68d2::__Cr_dtor_9bec2(this as *mut __optional_move_base_68d2);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_7018, __optional_move_base_ef52> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_b0eee(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_move_base_ef52::__Cr_ctor_in_place_t_tuple_7018_ref_3d4ef(
            this as *mut __optional_move_base_ef52,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_4c68a(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __optional_move_base_ef52::__Cr_ctor_in_place_t_tuple_7018_ref_39e2c(
            this as *mut __optional_move_base_ef52,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b184f(this: *mut Self) {
        __optional_move_base_ef52::__Cr_dtor_05fda(this as *mut __optional_move_base_ef52);
    }
}

impl __optional_copy_assign_base_7f57 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __optional_move_base_6426::ctor_in_place_t_tuple_a178_ref(this as *mut __optional_move_base_6426, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a9685(this: *mut Self) {
        __optional_move_base_6426::__Cr_dtor_d926a(this as *mut __optional_move_base_6426);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_5bd2, __optional_move_base_c725> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_b9cae(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_move_base_c725::__Cr_ctor_in_place_t_tuple_5bd2_ref_512a7(
            this as *mut __optional_move_base_c725,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_52c02(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __optional_move_base_c725::__Cr_ctor_in_place_t_tuple_5bd2_ref_3ba62(
            this as *mut __optional_move_base_c725,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2f13(this: *mut Self) {
        __optional_move_base_c725::__Cr_dtor_6438e(this as *mut __optional_move_base_c725);
    }
}

impl __optional_copy_assign_base_5281 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_82043(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_move_base_dc08::__Cr_ctor_in_place_t_tuple_44cc_ref_d21b6(
            this as *mut __optional_move_base_dc08,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_e3c26(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_move_base_dc08::__Cr_ctor_in_place_t_tuple_44cc_ref_ed4e2(
            this as *mut __optional_move_base_dc08,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4900f(this: *mut Self) {
        __optional_move_base_dc08::__Cr_dtor_eaa54(this as *mut __optional_move_base_dc08);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_b00af(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_move_base_tuple_string_CopyableAny_0::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_526ce(
            this as *mut __optional_move_base_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_10913(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __optional_move_base_tuple_string_CopyableAny_0::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_268fe(
            this as *mut __optional_move_base_tuple_string_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_94f41(this: *mut Self) {
        __optional_move_base_tuple_string_CopyableAny_0::__Cr_dtor_91811(
            this as *mut __optional_move_base_tuple_string_CopyableAny_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_string_string, __optional_move_base_tuple_string_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_84f6e(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_string_string,
    ) {
        __optional_move_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_da817(
            this as *mut __optional_move_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_f0bab(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_move_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_d8448(
            this as *mut __optional_move_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_5a17d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __optional_move_base_tuple_string_string_0::__Cr_ctor_in_place_t_tuple_string_string_ref_9a96f(
            this as *mut __optional_move_base_tuple_string_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f78f4(this: *mut Self) {
        __optional_move_base_tuple_string_string_0::__Cr_dtor_01afe(
            this as *mut __optional_move_base_tuple_string_string_0,
        );
    }
}

impl __optional_copy_assign_base_tuple_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_de2e3(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_move_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_e1de6(
            this as *mut __optional_move_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_b7188(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_move_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_48a4f(
            this as *mut __optional_move_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_dd0ba(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_move_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_2b7b7(
            this as *mut __optional_move_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0a96(this: *mut Self) {
        __optional_move_base_tuple_string_0::__Cr_dtor_c9bc4(this as *mut __optional_move_base_tuple_string_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_8356, __optional_move_base_5320> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_d8db8(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_move_base_5320::__Cr_new_in_place_t_tuple_8356_ref_20e16(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_84683(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self {
            base: __optional_move_base_5320::__Cr_new_in_place_t_tuple_8356_ref_355fe(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2a034(this: *mut Self) {
        __optional_move_base_5320::__Cr_dtor_accc8(this as *mut __optional_move_base_5320);
    }
}

impl __optional_copy_assign_base_tuple_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_3d25a(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_move_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_08023(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_83d48(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self {
            base: __optional_move_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_3b2b6(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_07aa9(this: *mut Self) {
        __optional_move_base_tuple_tuple_CopyableAny_0::__Cr_dtor_3ed88(
            this as *mut __optional_move_base_tuple_tuple_CopyableAny_0,
        );
    }
}

impl __optional_copy_assign_base_f0f6 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_7269c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_move_base_1f8a::__Cr_ctor_in_place_t_tuple_59d1_ref_e79a7(
            this as *mut __optional_move_base_1f8a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_74255(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_move_base_1f8a::__Cr_ctor_in_place_t_tuple_59d1_ref_c7db2(
            this as *mut __optional_move_base_1f8a,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8fb71(this: *mut Self) {
        __optional_move_base_1f8a::__Cr_dtor_25c08(this as *mut __optional_move_base_1f8a);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_d73d, __optional_move_base_0cf0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_97b59(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_move_base_0cf0::__Cr_ctor_in_place_t_tuple_d73d_ref_294bf(
            this as *mut __optional_move_base_0cf0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_f65e1(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __optional_move_base_0cf0::__Cr_ctor_in_place_t_tuple_d73d_ref_a73cd(
            this as *mut __optional_move_base_0cf0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_40231(this: *mut Self) {
        __optional_move_base_0cf0::__Cr_dtor_43412(this as *mut __optional_move_base_0cf0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0> {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_vector_i32_i32_ref(p1: in_place_t, p2: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __optional_move_base_tuple_vector_i32_i32_0::new_in_place_t_tuple_vector_i32_i32_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_9c38b(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_vector_i32_i32,
    ) {
        __optional_move_base_tuple_vector_i32_i32_0::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_36fda(
            this as *mut __optional_move_base_tuple_vector_i32_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_98173(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_vector_i32_i32,
    ) {
        __optional_move_base_tuple_vector_i32_i32_0::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_628be(
            this as *mut __optional_move_base_tuple_vector_i32_i32_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f1740(this: *mut Self) {
        __optional_move_base_tuple_vector_i32_i32_0::__Cr_dtor_7d917(
            this as *mut __optional_move_base_tuple_vector_i32_i32_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_dc04, __optional_move_base_ba1d> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4064f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_move_base_ba1d::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_c33cc(
            this as *mut __optional_move_base_ba1d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_f65a8(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __optional_move_base_ba1d::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_875b0(
            this as *mut __optional_move_base_ba1d,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1f6d9(this: *mut Self) {
        __optional_move_base_ba1d::__Cr_dtor_2abbc(this as *mut __optional_move_base_ba1d);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_f486, __optional_move_base_e903> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_f6155(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_move_base_e903::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_ee41b(
            this as *mut __optional_move_base_e903,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_762f8(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __optional_move_base_e903::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_94012(
            this as *mut __optional_move_base_e903,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_26388(this: *mut Self) {
        __optional_move_base_e903::__Cr_dtor_4eb20(this as *mut __optional_move_base_e903);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_d3fa, __optional_move_base_6f69> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_f1b66(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_move_base_6f69::__Cr_ctor_in_place_t_variant_d3fa_ref_47539(
            this as *mut __optional_move_base_6f69,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_a810e(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __optional_move_base_6f69::__Cr_ctor_in_place_t_variant_d3fa_ref_856c3(
            this as *mut __optional_move_base_6f69,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_be627(this: *mut Self) {
        __optional_move_base_6f69::__Cr_dtor_9c4fe(this as *mut __optional_move_base_6f69);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_e1d0, __optional_move_base_0988> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_1b655(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_move_base_0988::__Cr_ctor_in_place_t_variant_e1d0_ref_5de30(
            this as *mut __optional_move_base_0988,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_d5549(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __optional_move_base_0988::__Cr_ctor_in_place_t_variant_e1d0_ref_501c9(
            this as *mut __optional_move_base_0988,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dd6f0(this: *mut Self) {
        __optional_move_base_0988::__Cr_dtor_f8b96(this as *mut __optional_move_base_0988);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_00fe, __optional_move_base_d603> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_3dcb6(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_move_base_d603::__Cr_ctor_in_place_t_variant_00fe_ref_e82df(
            this as *mut __optional_move_base_d603,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_c6956(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __optional_move_base_d603::__Cr_ctor_in_place_t_variant_00fe_ref_62780(
            this as *mut __optional_move_base_d603,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2c881(this: *mut Self) {
        __optional_move_base_d603::__Cr_dtor_4c64c(this as *mut __optional_move_base_d603);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<variant_37e9, __optional_move_base_b664> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_b73cd(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_move_base_b664::__Cr_ctor_in_place_t_variant_37e9_ref_607c9(
            this as *mut __optional_move_base_b664,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_38e90(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __optional_move_base_b664::__Cr_ctor_in_place_t_variant_37e9_ref_cc01d(
            this as *mut __optional_move_base_b664,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a77c0(this: *mut Self) {
        __optional_move_base_b664::dtor(this as *mut __optional_move_base_b664);
    }

    #[inline]
    pub unsafe fn __Cr_new_d454e() -> Self {
        Self { base: __optional_move_base_b664::new(), _of: std::marker::PhantomData }
    }
}

impl __Cr___optional_copy_assign_base_bbc01<vector_string, __optional_move_base_vector_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2eb46(this: *mut Self) {
        __optional_move_base_vector_string_0::__Cr_dtor_a7fc6(this as *mut __optional_move_base_vector_string_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<vector_JsType, __optional_move_base_vector_u8_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_a1b3b(this: *mut Self, p1: in_place_t, p2: *const vector_JsType) {
        __optional_move_base_vector_u8_0::__Cr_ctor_in_place_t_vector_u8_ref_8e4a9(
            this as *mut __optional_move_base_vector_u8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_fb418(this: *mut Self, p1: in_place_t, p2: *mut vector_JsType) {
        __optional_move_base_vector_u8_0::__Cr_ctor_in_place_t_vector_u8_ref_31755(
            this as *mut __optional_move_base_vector_u8_0,
            p1,
            p2,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<IsolateWrapper, __optional_move_base_IsolateWrapper_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_53a74(this: *mut Self) {
        __optional_move_base_IsolateWrapper_0::__Cr_dtor_79722(this as *mut __optional_move_base_IsolateWrapper_0);
    }
}

impl __optional_copy_assign_base_Ptr_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_44cfb(this: *mut Self) {
        __optional_move_base_Ptr_0::__Cr_dtor_ef054(this as *mut __optional_move_base_Ptr_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<HandleScope, __optional_move_base_HandleScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_44612(this: *mut Self) {
        __optional_move_base_HandleScope_0::__Cr_dtor_108af(this as *mut __optional_move_base_HandleScope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8b2ac(this: *mut Self) {
        __optional_move_base_PersistentHandlesScope_0::__Cr_dtor_3c38d(
            this as *mut __optional_move_base_PersistentHandlesScope_0,
        );
    }
}

impl __optional_copy_assign_base_ZoneVector_CopyAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c0a3c(this: *mut Self) {
        __optional_move_base_ZoneVector_CopyAssignable_0::__Cr_dtor_5698f(
            this as *mut __optional_move_base_ZoneVector_CopyAssignable_0,
        );
    }
}

impl __optional_copy_assign_base_ZoneVector_MoveAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_db4f0(this: *mut Self) {
        __optional_move_base_ZoneVector_MoveAssignable_0::__Cr_dtor_611c9(
            this as *mut __optional_move_base_ZoneVector_MoveAssignable_0,
        );
    }
}

impl __optional_copy_assign_base_ZoneVector_NotAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_1db96(this: *mut Self) {
        __optional_move_base_ZoneVector_NotAssignable_0::__Cr_dtor_e8ae9(
            this as *mut __optional_move_base_ZoneVector_NotAssignable_0,
        );
    }
}

impl __optional_copy_assign_base_c209 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff8a5(this: *mut Self) {
        __optional_move_base_ef49::__Cr_dtor_7c20e(this as *mut __optional_move_base_ef49);
    }
}

impl __optional_copy_assign_base_1bfb {
    #[inline]
    pub unsafe fn __Cr_dtor_a7bda(this: *mut Self) {
        __optional_move_base_9708::__Cr_dtor_adb66(this as *mut __optional_move_base_9708);
    }
}

impl __optional_copy_assign_base_23bd {
    #[inline]
    pub unsafe fn __Cr_dtor_cc3fd(this: *mut Self) {
        __optional_move_base_ce21::__Cr_dtor_f8531(this as *mut __optional_move_base_ce21);
    }
}

impl __optional_copy_assign_base_04ad {
    #[inline]
    pub unsafe fn __Cr_dtor_20fdd(this: *mut Self) {
        __optional_move_base_5184::__Cr_dtor_caa17(this as *mut __optional_move_base_5184);
    }
}

impl __optional_copy_assign_base_920b {
    #[inline]
    pub unsafe fn __Cr_dtor_a355b(this: *mut Self) {
        __optional_move_base_d134::__Cr_dtor_b9c8f(this as *mut __optional_move_base_d134);
    }
}

impl __optional_copy_assign_base_1a6c {
    #[inline]
    pub unsafe fn __Cr_dtor_dd05e(this: *mut Self) {
        __optional_move_base_d23c::__Cr_dtor_1ef22(this as *mut __optional_move_base_d23c);
    }
}

impl __optional_copy_assign_base_243e {
    #[inline]
    pub unsafe fn __Cr_dtor_5c34b(this: *mut Self) {
        __optional_move_base_ed0a::__Cr_dtor_aa366(this as *mut __optional_move_base_ed0a);
    }
}

impl __optional_copy_assign_base_c2d9 {
    #[inline]
    pub unsafe fn __Cr_dtor_61f31(this: *mut Self) {
        __optional_move_base_450b::__Cr_dtor_9518d(this as *mut __optional_move_base_450b);
    }
}

impl __optional_copy_assign_base_5474 {
    #[inline]
    pub unsafe fn __Cr_dtor_1a022(this: *mut Self) {
        __optional_move_base_a36b::__Cr_dtor_6a72e(this as *mut __optional_move_base_a36b);
    }
}

impl __optional_copy_assign_base_1cc7 {
    #[inline]
    pub unsafe fn __Cr_dtor_09124(this: *mut Self) {
        __optional_move_base_033c::__Cr_dtor_d8dcd(this as *mut __optional_move_base_033c);
    }
}

impl __optional_copy_assign_base_dd19 {
    #[inline]
    pub unsafe fn __Cr_dtor_cfe4f(this: *mut Self) {
        __optional_move_base_e83e::__Cr_dtor_1792e(this as *mut __optional_move_base_e83e);
    }
}

impl __optional_copy_assign_base_f6b0 {
    #[inline]
    pub unsafe fn __Cr_dtor_31d4b(this: *mut Self) {
        __optional_move_base_47c2::__Cr_dtor_9417c(this as *mut __optional_move_base_47c2);
    }
}

impl __optional_copy_assign_base_a816 {
    #[inline]
    pub unsafe fn __Cr_dtor_4b80f(this: *mut Self) {
        __optional_move_base_05eb::__Cr_dtor_2d61d(this as *mut __optional_move_base_05eb);
    }
}

impl __optional_copy_assign_base_acca {
    #[inline]
    pub unsafe fn __Cr_dtor_857d5(this: *mut Self) {
        __optional_move_base_4ef6::__Cr_dtor_3bd3c(this as *mut __optional_move_base_4ef6);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_69180(this: *mut Self) {
        __optional_move_base_CodeSpaceWriteScope_0::__Cr_dtor_13084(
            this as *mut __optional_move_base_CodeSpaceWriteScope_0,
        );
    }
}

impl __optional_copy_assign_base_DictionaryEntry_vector_u8_0 {
    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_DictionaryEntry_vector_u8_0_ref(this: *mut Self, p1: *const Self) {
        __optional_move_base_DictionaryEntry_vector_u8_0::ctor___optional_move_base_DictionaryEntry_vector_u8_0_ref(
            this as *mut __optional_move_base_DictionaryEntry_vector_u8_0,
            p1 as *const __optional_move_base_DictionaryEntry_vector_u8_0,
        );
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_op_assign___optional_copy_assign_base_string_0_ref_778ed(
        this: *mut Self,
        __opt: *const Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_f4fa(&raw mut (*this).base.base.base, __opt);
        this
    }
}

impl __Cr___optional_move_assign_base_0df29<Span<IRObject>> {
    #[inline]
    pub unsafe fn new_in_place_t_vector_IRObject_ref(p1: in_place_t, p2: *const vector_IRObject) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<Span<IRObject>>::new_in_place_t_vector_IRObject_ref(p1, p2),
        }
    }
}

impl __Cr___optional_move_assign_base_0df29<bool> {
    #[inline]
    pub unsafe fn new_in_place_t___bit_reference_vector_bool_1_ref(
        p1: in_place_t,
        p2: __bit_reference<vector_bool>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<bool>::new_in_place_t___bit_reference_vector_bool_1_ref(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_move_assign_base_a32dd<CopyableAny, __optional_move_base_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_b5b45(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_in_place_t_CopyableAny_ref_2fdb7(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_CopyableAny_ref_1ccbc(p1: in_place_t, p2: *mut CopyableAny) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_in_place_t_CopyableAny_ref_58224(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab47a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_dtor_acc20(
            this as *mut __Cr___optional_copy_assign_base_bbc01<CopyableAny, __optional_move_base_CopyableAny_0>,
        );
    }
}

impl __optional_move_assign_base_DictionaryEntry_string_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_DictionaryEntry_string_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __optional_copy_assign_base_DictionaryEntry_string_0::ctor_in_place_t_DictionaryEntry_string_ref(
            this as *mut __optional_copy_assign_base_DictionaryEntry_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1a298(this: *mut Self) {
        __optional_copy_assign_base_DictionaryEntry_string_0::__Cr_dtor_3e94b(
            this as *mut __optional_copy_assign_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_DictionaryEntry_str_d124a(this: *mut Self, __opt: *const Self) {
        __optional_copy_assign_base_DictionaryEntry_string_0::__Cr_ctor___optional_copy_assign_base_DictionaryEntry_str_dd1fe(this as *mut __optional_copy_assign_base_DictionaryEntry_string_0, __opt as *const __optional_copy_assign_base_DictionaryEntry_string_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_DictionaryEntry_str_62267(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_DictionaryEntry_string_0::__Cr_ctor___optional_copy_assign_base_DictionaryEntry_str_af8de(this as *mut __optional_copy_assign_base_DictionaryEntry_string_0, p1 as *mut __optional_copy_assign_base_DictionaryEntry_string_0);
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_DictionaryEntry_string_0_ref(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_DictionaryEntry_string::__assign_from_0ac4(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl __Cr___optional_move_assign_base_a32dd<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c1755(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_dtor_ab48f(this as *mut __Cr___optional_copy_assign_base_bbc01<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_65f91(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __Cr___optional_copy_assign_base_bbc01::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_ctor_in_place_t_ASTNode_ref_b89ae(this as *mut __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_ASTNode_ref_d71a4(this: *mut Self, p1: in_place_t, p2: *mut ASTNode) {
        __Cr___optional_copy_assign_base_bbc01::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_ctor_in_place_t_ASTNode_ref_40e6a(this as *mut __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_60b3c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_dtor_af813(
            this as *mut __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_ASTNode_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ASTNode, __optional_move_base_ASTNode_0>::ctor___optional_copy_assign_base_ASTNode_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<ASTNode, __optional_move_base_ASTNode_0>);
    }

    #[inline]
    pub unsafe fn op_assign___optional_move_assign_base_ASTNode_0_ref(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base_ASTNode::__assign_from_1b54(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

impl __Cr___optional_move_assign_base_a32dd<IRObject, __optional_move_base_IRObject_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_IRObject_ref(this: *mut Self, p1: in_place_t, p2: *mut IRObject) {
        __Cr___optional_copy_assign_base_bbc01::<IRObject, __optional_move_base_IRObject_0>::ctor_in_place_t_IRObject_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<IRObject, __optional_move_base_IRObject_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e59c2(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<IRObject, __optional_move_base_IRObject_0>::__Cr_dtor_48faf(
            this as *mut __Cr___optional_copy_assign_base_bbc01<IRObject, __optional_move_base_IRObject_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_9dd51 {
    #[inline]
    pub unsafe fn __Cr_dtor_09d3a(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_ae08d::__Cr_dtor_483b0(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_ae08d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_0d082(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_ae08d::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_85fc1(this as *mut __Cr___optional_copy_assign_base_function_fn_0_ae08d, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_ae08d);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_d061e(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_ae08d::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1f541(this as *mut __Cr___optional_copy_assign_base_function_fn_0_ae08d, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_ae08d);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_6b195 {
    #[inline]
    pub unsafe fn __Cr_dtor_719c3(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_4d34e::__Cr_dtor_3389a(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_4d34e,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_23bf2(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_4d34e::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_cc384(this as *mut __Cr___optional_copy_assign_base_function_fn_0_4d34e, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_4d34e);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_f8f3b(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_4d34e::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1659d(this as *mut __Cr___optional_copy_assign_base_function_fn_0_4d34e, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_4d34e);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_126d3 {
    #[inline]
    pub unsafe fn __Cr_dtor_ee6bb(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_16899::__Cr_dtor_2ef3f(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_16899,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_5c5f2(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_16899::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_4c0a1(this as *mut __Cr___optional_copy_assign_base_function_fn_0_16899, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_16899);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_a9297(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_16899::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_64c5f(this as *mut __Cr___optional_copy_assign_base_function_fn_0_16899, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_16899);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_edbc4 {
    #[inline]
    pub unsafe fn __Cr_dtor_292a5(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_14fa7::__Cr_dtor_9f3e0(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_14fa7,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_0b9f0(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_14fa7::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_abdab(this as *mut __Cr___optional_copy_assign_base_function_fn_0_14fa7, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_14fa7);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_5094e(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_14fa7::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_e0b96(this as *mut __Cr___optional_copy_assign_base_function_fn_0_14fa7, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_14fa7);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_f25de {
    #[inline]
    pub unsafe fn __Cr_dtor_7f2fa(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_73c8a::__Cr_dtor_b8410(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_73c8a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_e55b5(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_73c8a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_6bc94(this as *mut __Cr___optional_copy_assign_base_function_fn_0_73c8a, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_73c8a);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_73544(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_73c8a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c0981(this as *mut __Cr___optional_copy_assign_base_function_fn_0_73c8a, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_73c8a);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_0094f {
    #[inline]
    pub unsafe fn __Cr_dtor_460a7(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_dtor_f3441(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_944cd(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_dtor_5f313(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_8a3cb(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_3f479(this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_c8f16);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_b9b88(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_cf866(this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_c8f16);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_de7ef(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_181ae(this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_e00ba(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_c8f16::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_52ab2(this as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_c8f16);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_7cd99 {
    #[inline]
    pub unsafe fn __Cr_dtor_0a917(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_7faa4::__Cr_dtor_6bf2c(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_7faa4,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_332df(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_7faa4::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c4416(this as *mut __Cr___optional_copy_assign_base_function_fn_0_7faa4, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_7faa4);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_19dc7(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_7faa4::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_0f1cb(this as *mut __Cr___optional_copy_assign_base_function_fn_0_7faa4, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_7faa4);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_f40e3 {
    #[inline]
    pub unsafe fn __Cr_dtor_8a11b(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91c0d::__Cr_dtor_a6ecd(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_91c0d,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_ec63a(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91c0d::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_1ce05(this as *mut __Cr___optional_copy_assign_base_function_fn_0_91c0d, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_91c0d);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_1b8b7(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91c0d::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_097d2(this as *mut __Cr___optional_copy_assign_base_function_fn_0_91c0d, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_91c0d);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_1c2aa {
    #[inline]
    pub unsafe fn __Cr_dtor_8a04d(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_dc125::__Cr_dtor_5d137(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_dc125,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_8d915(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_dc125::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_fd8c6(this as *mut __Cr___optional_copy_assign_base_function_fn_0_dc125, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_dc125);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_50c57(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_dc125::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_30978(this as *mut __Cr___optional_copy_assign_base_function_fn_0_dc125, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_dc125);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_bec74 {
    #[inline]
    pub unsafe fn __Cr_dtor_dd4aa(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aeb3a::__Cr_dtor_4d120(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_aeb3a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_a40bb(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aeb3a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_55bb6(this as *mut __Cr___optional_copy_assign_base_function_fn_0_aeb3a, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_aeb3a);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_f83c8(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aeb3a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_bde21(this as *mut __Cr___optional_copy_assign_base_function_fn_0_aeb3a, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_aeb3a);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_80680 {
    #[inline]
    pub unsafe fn __Cr_dtor_7b78a(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_9535a::__Cr_dtor_3c991(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_9535a,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_81d82(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_9535a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_c7262(this as *mut __Cr___optional_copy_assign_base_function_fn_0_9535a, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_9535a);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_f666c(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_9535a::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_54a6f(this as *mut __Cr___optional_copy_assign_base_function_fn_0_9535a, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_9535a);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_f07ac {
    #[inline]
    pub unsafe fn __Cr_dtor_23904(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aa552::__Cr_dtor_4be67(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_aa552,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_aa0c1(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aa552::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_60591(this as *mut __Cr___optional_copy_assign_base_function_fn_0_aa552, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_aa552);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_f3f61(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_aa552::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_3ab36(this as *mut __Cr___optional_copy_assign_base_function_fn_0_aa552, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_aa552);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_49beb {
    #[inline]
    pub unsafe fn __Cr_dtor_1269a(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_3f3b3::__Cr_dtor_11c65(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_3f3b3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_0dc0b(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_3f3b3::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_b7571(this as *mut __Cr___optional_copy_assign_base_function_fn_0_3f3b3, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_3f3b3);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_79650(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_3f3b3::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_d9a37(this as *mut __Cr___optional_copy_assign_base_function_fn_0_3f3b3, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_3f3b3);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_fd59c {
    #[inline]
    pub unsafe fn __Cr_dtor_1dbb3(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91ed4::__Cr_dtor_ba32e(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_91ed4,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_7d255(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91ed4::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_ee6a9(this as *mut __Cr___optional_copy_assign_base_function_fn_0_91ed4, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_91ed4);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_70a84(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_91ed4::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_bef83(this as *mut __Cr___optional_copy_assign_base_function_fn_0_91ed4, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_91ed4);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_a6278 {
    #[inline]
    pub unsafe fn __Cr_dtor_ed1b6(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_8c910::__Cr_dtor_a16af(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_8c910,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_cc1bf(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_8c910::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_ca946(this as *mut __Cr___optional_copy_assign_base_function_fn_0_8c910, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_8c910);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_73b67(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_8c910::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_11546(this as *mut __Cr___optional_copy_assign_base_function_fn_0_8c910, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_8c910);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_a66d8 {
    #[inline]
    pub unsafe fn __Cr_dtor_07e33(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_15918::__Cr_dtor_1cb54(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_15918,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_94697(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_15918::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_6d201(this as *mut __Cr___optional_copy_assign_base_function_fn_0_15918, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_15918);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_3afc1(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_15918::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_a6488(this as *mut __Cr___optional_copy_assign_base_function_fn_0_15918, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_15918);
    }
}

impl __Cr___optional_move_assign_base_function_fn_0_412e9 {
    #[inline]
    pub unsafe fn __Cr_dtor_76ce5(this: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_434d5::__Cr_dtor_aba73(
            this as *mut __Cr___optional_copy_assign_base_function_fn_0_434d5,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_d7717(this: *mut Self, __opt: *const Self) {
        __Cr___optional_copy_assign_base_function_fn_0_434d5::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_f21bc(this as *mut __Cr___optional_copy_assign_base_function_fn_0_434d5, __opt as *const __Cr___optional_copy_assign_base_function_fn_0_434d5);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___optional_move_assign_base_function_fn_0_ref_6e5d3(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_function_fn_0_434d5::__Cr_ctor___optional_copy_assign_base_function_fn_0_ref_fed3b(this as *mut __Cr___optional_copy_assign_base_function_fn_0_434d5, p1 as *mut __Cr___optional_copy_assign_base_function_fn_0_434d5);
    }
}

impl __Cr___optional_move_assign_base_a32dd<list_CopyableAny, __optional_move_base_list_CopyableAny_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_CopyableAny_ref(this: *mut Self, p1: in_place_t, p2: *mut list_CopyableAny) {
        __Cr___optional_copy_assign_base_bbc01::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::ctor_in_place_t_list_CopyableAny_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<list_CopyableAny, __optional_move_base_list_CopyableAny_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ae6f6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_dtor_69a26(this as *mut __Cr___optional_copy_assign_base_bbc01<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        list_ElementOfImplCorpusType,
        __optional_move_base_list_ElementOfImplCorpusType_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_list_ElementOfImplCorpusType_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_ElementOfImplCorpusType,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >::ctor_in_place_t_list_ElementOfImplCorpusType_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                list_ElementOfImplCorpusType,
                __optional_move_base_list_ElementOfImplCorpusType_0,
            >,
            p1,
            p2,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<list_i32, __optional_move_base_list_i32_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_i32_ref(this: *mut Self, p1: in_place_t, p2: *mut list_i32) {
        __Cr___optional_copy_assign_base_bbc01::<list_i32, __optional_move_base_list_i32_0>::ctor_in_place_t_list_i32_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<list_i32, __optional_move_base_list_i32_0>, p1, p2);
    }
}

impl __Cr___optional_move_assign_base_a32dd<list_6dd3, __optional_move_base_193f> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_6dd3_ref(this: *mut Self, p1: in_place_t, p2: *mut list_6dd3) {
        __Cr___optional_copy_assign_base_bbc01::<list_6dd3, __optional_move_base_193f>::ctor_in_place_t_list_6dd3_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<list_6dd3, __optional_move_base_193f>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f416f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<list_6dd3, __optional_move_base_193f>::__Cr_dtor_e66b5(
            this as *mut __Cr___optional_copy_assign_base_bbc01<list_6dd3, __optional_move_base_193f>,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        list_tuple_string_CopyableAny,
        __optional_move_base_list_tuple_string_CopyableAny_0,
    >
{
    #[inline]
    pub unsafe fn ctor_in_place_t_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut list_tuple_string_CopyableAny,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >::ctor_in_place_t_list_tuple_string_CopyableAny_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                list_tuple_string_CopyableAny,
                __optional_move_base_list_tuple_string_CopyableAny_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_961c3(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >::__Cr_dtor_e1a95(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                list_tuple_string_CopyableAny,
                __optional_move_base_list_tuple_string_CopyableAny_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<list_c7b7, __optional_move_base_a676> {
    #[inline]
    pub unsafe fn ctor_in_place_t_list_c7b7_ref(this: *mut Self, p1: in_place_t, p2: *mut list_c7b7) {
        __Cr___optional_copy_assign_base_bbc01::<list_c7b7, __optional_move_base_a676>::ctor_in_place_t_list_c7b7_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<list_c7b7, __optional_move_base_a676>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_48d78(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<list_c7b7, __optional_move_base_a676>::__Cr_dtor_eb7fd(
            this as *mut __Cr___optional_copy_assign_base_bbc01<list_c7b7, __optional_move_base_a676>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<list_24c3, __optional_move_base_7014> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_10894(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __Cr___optional_copy_assign_base_bbc01::<list_24c3, __optional_move_base_7014>::__Cr_ctor_in_place_t_list_24c3_ref_d1964(this as *mut __Cr___optional_copy_assign_base_bbc01<list_24c3, __optional_move_base_7014>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_list_24c3_ref_079a3(this: *mut Self, p1: in_place_t, p2: *mut list_24c3) {
        __Cr___optional_copy_assign_base_bbc01::<list_24c3, __optional_move_base_7014>::__Cr_ctor_in_place_t_list_24c3_ref_691a8(this as *mut __Cr___optional_copy_assign_base_bbc01<list_24c3, __optional_move_base_7014>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d0c5b(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<list_24c3, __optional_move_base_7014>::__Cr_dtor_d1947(
            this as *mut __Cr___optional_copy_assign_base_bbc01<list_24c3, __optional_move_base_7014>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_CopyableAny_7dda, __optional_move_base_20a9> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_c0ad7(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_46f8e(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_333b3(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_7dda,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_7c257(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29eac(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_dtor_c6686(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_CopyableAny_aefe, __optional_move_base_5ba3> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_6b725(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_0814d(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_ad3c3(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_aefe,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_229c7(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9fece(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_dtor_a38f6(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
        );
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        tuple_CopyableAny_CopyableAny,
        __optional_move_base_tuple_CopyableAny_CopyableAny_0,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_43e65(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_946b6(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_0c669(
        p1: in_place_t,
        p2: *mut tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_4a139(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_54ac6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >::__Cr_dtor_51e36(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >,
        );
    }
}

impl __optional_move_assign_base_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_06df1(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_c3049(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_CopyableAny_ref_faf92(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_de780(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_aea77(this: *mut Self) {
        __optional_copy_assign_base_tuple_CopyableAny_0::__Cr_dtor_0971d(
            this as *mut __optional_copy_assign_base_tuple_CopyableAny_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_b38f, __optional_move_base_df00> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_e106f(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_b38f, __optional_move_base_df00>::__Cr_new_in_place_t_tuple_b38f_ref_34234(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_b38f_ref_91124(p1: in_place_t, p2: *mut tuple_b38f) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_b38f, __optional_move_base_df00>::__Cr_new_in_place_t_tuple_b38f_ref_d5d2f(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_655cf(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_b38f, __optional_move_base_df00>::__Cr_dtor_4b428(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_b38f, __optional_move_base_df00>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_1705, __optional_move_base_b5c6> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_9b0b7(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_in_place_t_tuple_1705_ref_c17a5(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_1705_ref_aa779(p1: in_place_t, p2: *mut tuple_1705) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_in_place_t_tuple_1705_ref_54b5d(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c16b5(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_1705, __optional_move_base_b5c6>::__Cr_dtor_ecc9e(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_1705, __optional_move_base_b5c6>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_c20e, __optional_move_base_0b0c> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_526a0(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_in_place_t_tuple_c20e_ref_20750(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_c20e_ref_1aae3(p1: in_place_t, p2: *mut tuple_c20e) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_in_place_t_tuple_c20e_ref_d1e98(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1fdea(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_c20e, __optional_move_base_0b0c>::__Cr_dtor_2fc21(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_c20e, __optional_move_base_0b0c>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_5abf, __optional_move_base_97d7> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_d37e0(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_in_place_t_tuple_5abf_ref_83597(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_5abf_ref_0cda7(p1: in_place_t, p2: *mut tuple_5abf) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_in_place_t_tuple_5abf_ref_05fc1(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e9042(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_5abf, __optional_move_base_97d7>::__Cr_dtor_a9dd8(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_5abf, __optional_move_base_97d7>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_8723, __optional_move_base_c03d> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_2a77a(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_8723, __optional_move_base_c03d>::__Cr_ctor_in_place_t_tuple_8723_ref_fe259(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_8723, __optional_move_base_c03d>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_8723_ref_21b80(this: *mut Self, p1: in_place_t, p2: *mut tuple_8723) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_8723, __optional_move_base_c03d>::__Cr_ctor_in_place_t_tuple_8723_ref_e0bac(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_8723, __optional_move_base_c03d>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_599d4(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_8723, __optional_move_base_c03d>::__Cr_dtor_859b0(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_8723, __optional_move_base_c03d>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_292b, __optional_move_base_df65> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_46a62(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_292b, __optional_move_base_df65>::__Cr_new_in_place_t_tuple_292b_ref_0e62e(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_292b_ref_496b6(p1: in_place_t, p2: *mut tuple_292b) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_292b, __optional_move_base_df65>::__Cr_new_in_place_t_tuple_292b_ref_78c78(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e4ca2(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_292b, __optional_move_base_df65>::__Cr_dtor_cf0e1(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_292b, __optional_move_base_df65>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_6dd94(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_7ee3f(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_9bab3(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_d1f23(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f0759(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_dtor_1ec46(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>);
    }
}

impl
    __Cr___optional_move_assign_base_a32dd<
        tuple_i32_i32_vector_u8_bool,
        __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
    >
{
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >::new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_46e36(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_dc523(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_8680c(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_4b05f(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7d5ec(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_dtor_720f6(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0> {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_i32_i32_vector_u8_ref(p1: in_place_t, p2: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                tuple_i32_i32_vector_u8,
                __optional_move_base_tuple_i32_i32_vector_u8_0,
            >::new_in_place_t_tuple_i32_i32_vector_u8_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_4ae8e(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_782ba(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_a4e28(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_59585(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6f87(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_dtor_09cdf(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>);
    }
}

impl __optional_move_assign_base_tuple_list_CopyableAny_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_CopyableAny_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __optional_copy_assign_base_tuple_list_CopyableAny_0::ctor_in_place_t_tuple_list_CopyableAny_ref(
            this as *mut __optional_copy_assign_base_tuple_list_CopyableAny_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_98946(this: *mut Self) {
        __optional_copy_assign_base_tuple_list_CopyableAny_0::__Cr_dtor_ebcc2(
            this as *mut __optional_copy_assign_base_tuple_list_CopyableAny_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_ce6b0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_d6f0d(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_db229(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_list_i32_list_i32,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_4ad3a(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bb211(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_dtor_7c8fe(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_fff1, __optional_move_base_4f15> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_8c151(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_fff1, __optional_move_base_4f15>::__Cr_ctor_in_place_t_tuple_fff1_ref_3411c(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_fff1, __optional_move_base_4f15>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_fff1_ref_a1b4f(this: *mut Self, p1: in_place_t, p2: *mut tuple_fff1) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_fff1, __optional_move_base_4f15>::__Cr_ctor_in_place_t_tuple_fff1_ref_5b2aa(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_fff1, __optional_move_base_4f15>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_302b2(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_fff1, __optional_move_base_4f15>::__Cr_dtor_0b8ef(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_fff1, __optional_move_base_4f15>,
        );
    }
}

impl __optional_move_assign_base_ad9a {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __optional_copy_assign_base_7178::ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
            this as *mut __optional_copy_assign_base_7178,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d9172(this: *mut Self) {
        __optional_copy_assign_base_7178::__Cr_dtor_eec6a(this as *mut __optional_copy_assign_base_7178);
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_4b37, __optional_move_base_68d2> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_35b91(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_4b37, __optional_move_base_68d2>::__Cr_ctor_in_place_t_tuple_4b37_ref_f0487(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_4b37, __optional_move_base_68d2>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_4b37_ref_8272b(this: *mut Self, p1: in_place_t, p2: *mut tuple_4b37) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_4b37, __optional_move_base_68d2>::__Cr_ctor_in_place_t_tuple_4b37_ref_5e933(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_4b37, __optional_move_base_68d2>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2fd3(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_4b37, __optional_move_base_68d2>::__Cr_dtor_f82ec(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_4b37, __optional_move_base_68d2>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_7018, __optional_move_base_ef52> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_4b052(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_7018, __optional_move_base_ef52>::__Cr_ctor_in_place_t_tuple_7018_ref_b0eee(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_7018, __optional_move_base_ef52>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_7018_ref_cb4c3(this: *mut Self, p1: in_place_t, p2: *mut tuple_7018) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_7018, __optional_move_base_ef52>::__Cr_ctor_in_place_t_tuple_7018_ref_4c68a(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_7018, __optional_move_base_ef52>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b4654(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_7018, __optional_move_base_ef52>::__Cr_dtor_b184f(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_7018, __optional_move_base_ef52>,
        );
    }
}

impl __optional_move_assign_base_7667 {
    #[inline]
    pub unsafe fn ctor_in_place_t_tuple_a178_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_c801>,
    ) {
        __optional_copy_assign_base_7f57::ctor_in_place_t_tuple_a178_ref(
            this as *mut __optional_copy_assign_base_7f57,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b6195(this: *mut Self) {
        __optional_copy_assign_base_7f57::__Cr_dtor_a9685(this as *mut __optional_copy_assign_base_7f57);
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_5bd2, __optional_move_base_c725> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_b2a77(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_5bd2, __optional_move_base_c725>::__Cr_ctor_in_place_t_tuple_5bd2_ref_b9cae(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_5bd2, __optional_move_base_c725>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_5bd2_ref_0c782(this: *mut Self, p1: in_place_t, p2: *mut tuple_5bd2) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_5bd2, __optional_move_base_c725>::__Cr_ctor_in_place_t_tuple_5bd2_ref_52c02(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_5bd2, __optional_move_base_c725>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bd29c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_5bd2, __optional_move_base_c725>::__Cr_dtor_b2f13(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_5bd2, __optional_move_base_c725>,
        );
    }
}

impl __optional_move_assign_base_adb3 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_f0848(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_copy_assign_base_5281::__Cr_ctor_in_place_t_tuple_44cc_ref_e3c26(
            this as *mut __optional_copy_assign_base_5281,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_44cc_ref_9dcf6(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __optional_copy_assign_base_5281::__Cr_ctor_in_place_t_tuple_44cc_ref_82043(
            this as *mut __optional_copy_assign_base_5281,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_66249(this: *mut Self) {
        __optional_copy_assign_base_5281::__Cr_dtor_4900f(this as *mut __optional_copy_assign_base_5281);
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_bc806(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_10913(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_9ba2f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_CopyableAny,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_b00af(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29f9e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_dtor_94f41(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_string_string, __optional_move_base_tuple_string_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_9a818(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_string_string,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_84f6e(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_string_string, __optional_move_base_tuple_string_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_7ce73(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_f0bab(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_string_string, __optional_move_base_tuple_string_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_string_ref_c82ac(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_string_string,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_5a17d(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_string_string, __optional_move_base_tuple_string_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cdd62(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_dtor_f78f4(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_string_string, __optional_move_base_tuple_string_string_0>);
    }
}

impl __optional_move_assign_base_tuple_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_e6d81(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_de2e3(
            this as *mut __optional_copy_assign_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_411c0(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_b7188(
            this as *mut __optional_copy_assign_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_string_ref_0ff05(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_copy_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_dd0ba(
            this as *mut __optional_copy_assign_base_tuple_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fd6a6(this: *mut Self) {
        __optional_copy_assign_base_tuple_string_0::__Cr_dtor_a0a96(
            this as *mut __optional_copy_assign_base_tuple_string_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_8356, __optional_move_base_5320> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_e7ad4(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_8356, __optional_move_base_5320>::__Cr_new_in_place_t_tuple_8356_ref_d8db8(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_8356_ref_bd0cf(p1: in_place_t, p2: *mut tuple_8356) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<tuple_8356, __optional_move_base_5320>::__Cr_new_in_place_t_tuple_8356_ref_84683(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c984e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_8356, __optional_move_base_5320>::__Cr_dtor_2a034(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_8356, __optional_move_base_5320>,
        );
    }
}

impl __optional_move_assign_base_tuple_tuple_CopyableAny_0 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_6f720(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self { base: __optional_copy_assign_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_83d48(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_e645c(
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) -> Self {
        Self { base: __optional_copy_assign_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_3d25a(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c818d(this: *mut Self) {
        __optional_copy_assign_base_tuple_tuple_CopyableAny_0::__Cr_dtor_07aa9(
            this as *mut __optional_copy_assign_base_tuple_tuple_CopyableAny_0,
        );
    }
}

impl __optional_move_assign_base_3fb8 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_1290d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_copy_assign_base_f0f6::__Cr_ctor_in_place_t_tuple_59d1_ref_7269c(
            this as *mut __optional_copy_assign_base_f0f6,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_59d1_ref_b4e35(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __optional_copy_assign_base_f0f6::__Cr_ctor_in_place_t_tuple_59d1_ref_74255(
            this as *mut __optional_copy_assign_base_f0f6,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_56fd1(this: *mut Self) {
        __optional_copy_assign_base_f0f6::__Cr_dtor_8fb71(this as *mut __optional_copy_assign_base_f0f6);
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_d73d, __optional_move_base_0cf0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_63269(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_d73d, __optional_move_base_0cf0>::__Cr_ctor_in_place_t_tuple_d73d_ref_97b59(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_d73d, __optional_move_base_0cf0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_d73d_ref_62664(this: *mut Self, p1: in_place_t, p2: *mut tuple_d73d) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_d73d, __optional_move_base_0cf0>::__Cr_ctor_in_place_t_tuple_d73d_ref_f65e1(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_d73d, __optional_move_base_0cf0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1c46f(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_d73d, __optional_move_base_0cf0>::__Cr_dtor_40231(
            this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_d73d, __optional_move_base_0cf0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0> {
    #[inline]
    pub unsafe fn new_in_place_t_tuple_vector_i32_i32_ref(p1: in_place_t, p2: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                tuple_vector_i32_i32,
                __optional_move_base_tuple_vector_i32_i32_0,
            >::new_in_place_t_tuple_vector_i32_i32_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_c7b69(
        this: *mut Self,
        p1: in_place_t,
        p2: *const tuple_vector_i32_i32,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_9c38b(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_674b1(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut tuple_vector_i32_i32,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_98173(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7c59(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_dtor_f1740(this as *mut __Cr___optional_copy_assign_base_bbc01<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_dc04, __optional_move_base_ba1d> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_b5c0b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_f65a8(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_dc04, __optional_move_base_ba1d>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_5b015(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_dc04,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_4064f(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_dc04, __optional_move_base_ba1d>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8d7d7(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_dtor_1f6d9(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_f486, __optional_move_base_e903> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_e29a7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_762f8(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_f486, __optional_move_base_e903>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_c2edb(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut variant_CopyableAny_f486,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_f6155(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_f486, __optional_move_base_e903>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1f3c9(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_dtor_26388(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_CopyableAny_f486, __optional_move_base_e903>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_d3fa, __optional_move_base_6f69> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_fe3cd(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __Cr___optional_copy_assign_base_bbc01::<variant_d3fa, __optional_move_base_6f69>::__Cr_ctor_in_place_t_variant_d3fa_ref_a810e(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_d3fa, __optional_move_base_6f69>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_d3fa_ref_4ee13(this: *mut Self, p1: in_place_t, p2: *mut variant_d3fa) {
        __Cr___optional_copy_assign_base_bbc01::<variant_d3fa, __optional_move_base_6f69>::__Cr_ctor_in_place_t_variant_d3fa_ref_f1b66(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_d3fa, __optional_move_base_6f69>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_81729(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_d3fa, __optional_move_base_6f69>::__Cr_dtor_be627(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_d3fa, __optional_move_base_6f69>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_e1d0, __optional_move_base_0988> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_02ce1(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __Cr___optional_copy_assign_base_bbc01::<variant_e1d0, __optional_move_base_0988>::__Cr_ctor_in_place_t_variant_e1d0_ref_d5549(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_e1d0, __optional_move_base_0988>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_e1d0_ref_913ce(this: *mut Self, p1: in_place_t, p2: *mut variant_e1d0) {
        __Cr___optional_copy_assign_base_bbc01::<variant_e1d0, __optional_move_base_0988>::__Cr_ctor_in_place_t_variant_e1d0_ref_1b655(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_e1d0, __optional_move_base_0988>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9f36c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_e1d0, __optional_move_base_0988>::__Cr_dtor_dd6f0(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_e1d0, __optional_move_base_0988>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_00fe, __optional_move_base_d603> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_7df22(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __Cr___optional_copy_assign_base_bbc01::<variant_00fe, __optional_move_base_d603>::__Cr_ctor_in_place_t_variant_00fe_ref_c6956(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_00fe, __optional_move_base_d603>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_00fe_ref_2d0b4(this: *mut Self, p1: in_place_t, p2: *mut variant_00fe) {
        __Cr___optional_copy_assign_base_bbc01::<variant_00fe, __optional_move_base_d603>::__Cr_ctor_in_place_t_variant_00fe_ref_3dcb6(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_00fe, __optional_move_base_d603>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f7fa(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_00fe, __optional_move_base_d603>::__Cr_dtor_2c881(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_00fe, __optional_move_base_d603>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<variant_37e9, __optional_move_base_b664> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_cf066(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __Cr___optional_copy_assign_base_bbc01::<variant_37e9, __optional_move_base_b664>::__Cr_ctor_in_place_t_variant_37e9_ref_38e90(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_37e9, __optional_move_base_b664>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_variant_37e9_ref_28e10(this: *mut Self, p1: in_place_t, p2: *mut variant_37e9) {
        __Cr___optional_copy_assign_base_bbc01::<variant_37e9, __optional_move_base_b664>::__Cr_ctor_in_place_t_variant_37e9_ref_b73cd(this as *mut __Cr___optional_copy_assign_base_bbc01<variant_37e9, __optional_move_base_b664>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_12b6c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<variant_37e9, __optional_move_base_b664>::__Cr_dtor_a77c0(
            this as *mut __Cr___optional_copy_assign_base_bbc01<variant_37e9, __optional_move_base_b664>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_0ec4e() -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<variant_37e9, __optional_move_base_b664>::__Cr_new_d454e(),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_assign_base_a32dd<vector_string, __optional_move_base_vector_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_881e6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<vector_string, __optional_move_base_vector_string_0>::__Cr_dtor_2eb46(
            this as *mut __Cr___optional_copy_assign_base_bbc01<vector_string, __optional_move_base_vector_string_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<vector_JsType, __optional_move_base_vector_u8_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_b9aaa(this: *mut Self, p1: in_place_t, p2: *const vector_JsType) {
        __Cr___optional_copy_assign_base_bbc01::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_ctor_in_place_t_vector_u8_ref_a1b3b(this as *mut __Cr___optional_copy_assign_base_bbc01<vector_JsType, __optional_move_base_vector_u8_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_vector_u8_ref_eac64(this: *mut Self, p1: in_place_t, p2: *mut vector_JsType) {
        __Cr___optional_copy_assign_base_bbc01::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_ctor_in_place_t_vector_u8_ref_fb418(this as *mut __Cr___optional_copy_assign_base_bbc01<vector_JsType, __optional_move_base_vector_u8_0>, p1, p2);
    }
}

impl __Cr___optional_move_assign_base_a32dd<IsolateWrapper, __optional_move_base_IsolateWrapper_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_71b20(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<IsolateWrapper, __optional_move_base_IsolateWrapper_0>::__Cr_dtor_53a74(this as *mut __Cr___optional_copy_assign_base_bbc01<IsolateWrapper, __optional_move_base_IsolateWrapper_0>);
    }
}

impl __optional_move_assign_base_Ptr_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_3d61a(this: *mut Self) {
        __optional_copy_assign_base_Ptr_0::__Cr_dtor_44cfb(this as *mut __optional_copy_assign_base_Ptr_0);
    }
}

impl __Cr___optional_move_assign_base_a32dd<HandleScope, __optional_move_base_HandleScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_2b4c6(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<HandleScope, __optional_move_base_HandleScope_0>::__Cr_dtor_44612(
            this as *mut __Cr___optional_copy_assign_base_bbc01<HandleScope, __optional_move_base_HandleScope_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a12ae(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_dtor_8b2ac(this as *mut __Cr___optional_copy_assign_base_bbc01<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>);
    }
}

impl __optional_move_assign_base_ZoneVector_CopyAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_48444(this: *mut Self) {
        __optional_copy_assign_base_ZoneVector_CopyAssignable_0::__Cr_dtor_c0a3c(
            this as *mut __optional_copy_assign_base_ZoneVector_CopyAssignable_0,
        );
    }
}

impl __optional_move_assign_base_ZoneVector_MoveAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_05ad3(this: *mut Self) {
        __optional_copy_assign_base_ZoneVector_MoveAssignable_0::__Cr_dtor_db4f0(
            this as *mut __optional_copy_assign_base_ZoneVector_MoveAssignable_0,
        );
    }
}

impl __optional_move_assign_base_ZoneVector_NotAssignable_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cf236(this: *mut Self) {
        __optional_copy_assign_base_ZoneVector_NotAssignable_0::__Cr_dtor_1db96(
            this as *mut __optional_copy_assign_base_ZoneVector_NotAssignable_0,
        );
    }
}

impl __optional_move_assign_base_cb29 {
    #[inline]
    pub unsafe fn __Cr_dtor_f58d0(this: *mut Self) {
        __optional_copy_assign_base_c209::__Cr_dtor_ff8a5(this as *mut __optional_copy_assign_base_c209);
    }
}

impl __optional_move_assign_base_76bf {
    #[inline]
    pub unsafe fn __Cr_dtor_54319(this: *mut Self) {
        __optional_copy_assign_base_1bfb::__Cr_dtor_a7bda(this as *mut __optional_copy_assign_base_1bfb);
    }
}

impl __optional_move_assign_base_df90 {
    #[inline]
    pub unsafe fn __Cr_dtor_f3987(this: *mut Self) {
        __optional_copy_assign_base_23bd::__Cr_dtor_cc3fd(this as *mut __optional_copy_assign_base_23bd);
    }
}

impl __optional_move_assign_base_01dc {
    #[inline]
    pub unsafe fn __Cr_dtor_ab9c8(this: *mut Self) {
        __optional_copy_assign_base_04ad::__Cr_dtor_20fdd(this as *mut __optional_copy_assign_base_04ad);
    }
}

impl __optional_move_assign_base_e2f4 {
    #[inline]
    pub unsafe fn __Cr_dtor_033cb(this: *mut Self) {
        __optional_copy_assign_base_920b::__Cr_dtor_a355b(this as *mut __optional_copy_assign_base_920b);
    }
}

impl __optional_move_assign_base_d263 {
    #[inline]
    pub unsafe fn __Cr_dtor_671b7(this: *mut Self) {
        __optional_copy_assign_base_1a6c::__Cr_dtor_dd05e(this as *mut __optional_copy_assign_base_1a6c);
    }
}

impl __optional_move_assign_base_1a10 {
    #[inline]
    pub unsafe fn __Cr_dtor_a1e55(this: *mut Self) {
        __optional_copy_assign_base_243e::__Cr_dtor_5c34b(this as *mut __optional_copy_assign_base_243e);
    }
}

impl __optional_move_assign_base_709d {
    #[inline]
    pub unsafe fn __Cr_dtor_b8e46(this: *mut Self) {
        __optional_copy_assign_base_c2d9::__Cr_dtor_61f31(this as *mut __optional_copy_assign_base_c2d9);
    }
}

impl __optional_move_assign_base_30da {
    #[inline]
    pub unsafe fn __Cr_dtor_b48b8(this: *mut Self) {
        __optional_copy_assign_base_5474::__Cr_dtor_1a022(this as *mut __optional_copy_assign_base_5474);
    }
}

impl __optional_move_assign_base_49fb {
    #[inline]
    pub unsafe fn __Cr_dtor_3cfbd(this: *mut Self) {
        __optional_copy_assign_base_1cc7::__Cr_dtor_09124(this as *mut __optional_copy_assign_base_1cc7);
    }
}

impl __optional_move_assign_base_55de {
    #[inline]
    pub unsafe fn __Cr_dtor_d01cf(this: *mut Self) {
        __optional_copy_assign_base_dd19::__Cr_dtor_cfe4f(this as *mut __optional_copy_assign_base_dd19);
    }
}

impl __optional_move_assign_base_6b1f {
    #[inline]
    pub unsafe fn __Cr_dtor_b3c81(this: *mut Self) {
        __optional_copy_assign_base_f6b0::__Cr_dtor_31d4b(this as *mut __optional_copy_assign_base_f6b0);
    }
}

impl __optional_move_assign_base_dafe {
    #[inline]
    pub unsafe fn __Cr_dtor_2a04d(this: *mut Self) {
        __optional_copy_assign_base_a816::__Cr_dtor_4b80f(this as *mut __optional_copy_assign_base_a816);
    }
}

impl __optional_move_assign_base_97b9 {
    #[inline]
    pub unsafe fn __Cr_dtor_e8ff2(this: *mut Self) {
        __optional_copy_assign_base_acca::__Cr_dtor_857d5(this as *mut __optional_copy_assign_base_acca);
    }
}

impl __Cr___optional_move_assign_base_a32dd<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_611fc(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>::__Cr_dtor_69180(this as *mut __Cr___optional_copy_assign_base_bbc01<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>);
    }
}

impl __optional_move_assign_base_DictionaryEntry_vector_u8_0 {
    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_DictionaryEntry_vector_u8_0_ref(
        this: *mut Self,
        __opt: *const Self,
    ) {
        __optional_copy_assign_base_DictionaryEntry_vector_u8_0::ctor___optional_copy_assign_base_DictionaryEntry_vector_u8_0_ref(this as *mut __optional_copy_assign_base_DictionaryEntry_vector_u8_0, __opt as *const __optional_copy_assign_base_DictionaryEntry_vector_u8_0);
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_op_assign___optional_move_assign_base_string_0_ref_7b0d5(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        __optional_copy_assign_base_string_0::__Cr_op_assign___optional_copy_assign_base_string_0_ref_778ed(
            this as *mut __optional_copy_assign_base_string_0,
            p1 as *const __optional_copy_assign_base_string_0,
        );
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>) {
        __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_dtor_255f8(this)
    }
}

impl __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_255f8(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_dtor_ab47a(
            this as *mut __Cr___optional_move_assign_base_a32dd<CopyableAny, __optional_move_base_CopyableAny_0>,
        );
    }

    #[inline]
    pub unsafe fn new_CopyableAny_ref_0(__v: *mut CopyableAny) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_in_place_t_CopyableAny_ref_b5b45(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_CopyableAny_0(__v: *mut CopyableAny) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_new_in_place_t_CopyableAny_ref_1ccbc(in_place, __v), _of: std::marker::PhantomData }
    }

    /// LWG2756
    #[inline]
    pub unsafe fn op_assign_CopyableAny_0(this: *mut Self, __v: *mut CopyableAny) -> *mut Self {
        if __optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base)
        {
            CopyableAny::internal_op_assign_CopyableAny_ref_dd759(
                __optional_storage_base_CopyableAny::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_CopyableAny::__construct_CopyableAny(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_CopyableAny_0(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        __Cr___optional_destruct_base_85709::<CopyableAny>::__Cr_reset_6e386(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CopyableAny::__construct_CopyableAny(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_CopyableAny::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_DictionaryEntry_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_DictionaryEntry_string) {
        optional_DictionaryEntry_string::__Cr_dtor_03a7d(this)
    }
}

impl optional_DictionaryEntry_string {
    #[inline]
    pub unsafe fn __Cr_dtor_03a7d(this: *mut Self) {
        __optional_move_assign_base_DictionaryEntry_string_0::__Cr_dtor_1a298(
            this as *mut __optional_move_assign_base_DictionaryEntry_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_DictionaryEntry_string_ref_974f4(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_DictionaryEntry_string_0::__Cr_ctor___optional_move_assign_base_DictionaryEntry_str_d124a(this as *mut __optional_move_assign_base_DictionaryEntry_string_0, p1 as *const __optional_move_assign_base_DictionaryEntry_string_0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_DictionaryEntry_string_ref_aed1f(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_DictionaryEntry_string_0::__Cr_ctor___optional_move_assign_base_DictionaryEntry_str_62267(this as *mut __optional_move_assign_base_DictionaryEntry_string_0, p1 as *mut __optional_move_assign_base_DictionaryEntry_string_0);
    }

    #[inline]
    pub unsafe fn ctor_DictionaryEntry_string_0(this: *mut Self, __v: *mut DictionaryEntry<basic_string<i8>>) {
        __optional_move_assign_base_DictionaryEntry_string_0::ctor_in_place_t_DictionaryEntry_string_ref(
            this as *mut __optional_move_assign_base_DictionaryEntry_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_86729(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __optional_destruct_base_DictionaryEntry_string_0::__Cr_reset_33731(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_optional_DictionaryEntry_string_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_DictionaryEntry_string_0::op_assign___optional_move_assign_base_DictionaryEntry_string_0_ref(this as *mut __optional_move_assign_base_DictionaryEntry_string_0, p1 as *mut __optional_move_assign_base_DictionaryEntry_string_0);
        this
    }

    #[inline]
    pub unsafe fn op_assign_DictionaryEntry_string_ref_0(
        this: *mut Self,
        __v: *const DictionaryEntry<basic_string<i8>>,
    ) -> *mut Self {
        if __optional_storage_base_DictionaryEntry_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            DictionaryEntry::<basic_string<i8>>::internal_op_assign_DictionaryEntry_string_ref_61846(
                __optional_storage_base_DictionaryEntry_string::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_DictionaryEntry_string::__construct_DictionaryEntry_string_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_DictionaryEntry_string_0(
        this: *mut Self,
        __v: *mut DictionaryEntry<basic_string<i8>>,
    ) -> *mut Self {
        if __optional_storage_base_DictionaryEntry_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            DictionaryEntry::<basic_string<i8>>::internal_op_assign_DictionaryEntry_string_ref_ce695(
                __optional_storage_base_DictionaryEntry_string::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_DictionaryEntry_string::__construct_DictionaryEntry_string(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl rt::Destroy for optional_DictionaryEntry_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_DictionaryEntry_vector_i32) {
        optional_DictionaryEntry_vector_i32::__Cr_dtor_73f19(this)
    }
}

impl rt::Destroy for optional_DictionaryEntry_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_DictionaryEntry_vector_u8) {
        optional_DictionaryEntry_vector_u8::__Cr_dtor_73f19(this)
    }
}

impl rt::Destroy for optional_DictionaryEntry_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_DictionaryEntry_vector_u16) {
        optional_DictionaryEntry_vector_u16::__Cr_dtor_73f19(this)
    }
}

impl __Cr_optional_695cf<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_47475(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>::__Cr_dtor_c1755(this as *mut __Cr___optional_move_assign_base_a32dd<FuzzTestFuzzerImpl_Input, __optional_move_base_Input_0>);
    }

    #[inline]
    pub unsafe fn op_assign_Input_ref_0(this: *mut Self, __v: *const FuzzTestFuzzerImpl_Input) -> *mut Self {
        if __optional_storage_base_Input::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_7c482(
                __optional_storage_base_Input::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Input::__construct_Input_ref(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_Input_0(this: *mut Self, __v: *mut FuzzTestFuzzerImpl_Input) -> *mut Self {
        if __optional_storage_base_Input::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_9045d(
                __optional_storage_base_Input::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_Input::__construct_Input(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl rt::Destroy for __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>) {
        __Cr_optional_695cf::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_dtor_f2455(this)
    }
}

impl __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f2455(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_dtor_60b3c(
            this as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_ASTNode_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ASTNode, __optional_move_base_ASTNode_0>::ctor___optional_move_assign_base_ASTNode_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>);
    }

    #[inline]
    pub unsafe fn ctor_ASTNode_ref_0(this: *mut Self, __v: *mut ASTNode) {
        __Cr___optional_move_assign_base_a32dd::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_ctor_in_place_t_ASTNode_ref_d71a4(this as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_ASTNode_0(this: *mut Self, __v: *mut ASTNode) {
        __Cr___optional_move_assign_base_a32dd::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_ctor_in_place_t_ASTNode_ref_65f91(this as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn op_assign_optional_ASTNode_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<ASTNode, __optional_move_base_ASTNode_0>::op_assign___optional_move_assign_base_ASTNode_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<ASTNode, __optional_move_base_ASTNode_0>);
        this
    }

    #[inline]
    pub unsafe fn emplace_ASTNode_0(this: *mut Self, __args: *mut ASTNode) -> *mut ASTNode {
        __Cr___optional_destruct_base_85709::<ASTNode>::__Cr_reset_3eb09(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ASTNode::__construct_ASTNode(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_ASTNode::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<IRObject, __optional_move_base_IRObject_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<IRObject, __optional_move_base_IRObject_0>) {
        __Cr_optional_695cf::<IRObject, __optional_move_base_IRObject_0>::__Cr_dtor_fa425(this)
    }
}

impl __Cr_optional_695cf<IRObject, __optional_move_base_IRObject_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_fa425(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<IRObject, __optional_move_base_IRObject_0>::__Cr_dtor_e59c2(
            this as *mut __Cr___optional_move_assign_base_a32dd<IRObject, __optional_move_base_IRObject_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_IRObject_0(this: *mut Self, __v: *mut IRObject) {
        __Cr___optional_move_assign_base_a32dd::<IRObject, __optional_move_base_IRObject_0>::ctor_in_place_t_IRObject_ref(this as *mut __Cr___optional_move_assign_base_a32dd<IRObject, __optional_move_base_IRObject_0>, in_place, __v);
    }
}

impl __Cr_optional_function_fn_67f72 {
    #[inline]
    pub unsafe fn __Cr_dtor_5a733(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_9dd51::__Cr_dtor_09d3a(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_9dd51,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_c0db1(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_9dd51::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_0d082(this as *mut __Cr___optional_move_assign_base_function_fn_0_9dd51, p1 as *const __Cr___optional_move_assign_base_function_fn_0_9dd51);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_2f473(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_9dd51::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_d061e(this as *mut __Cr___optional_move_assign_base_function_fn_0_9dd51, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_9dd51);
    }
}

impl __Cr_optional_function_fn_69778 {
    #[inline]
    pub unsafe fn __Cr_dtor_fe728(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_6b195::__Cr_dtor_719c3(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_6b195,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_2f27d(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_6b195::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_23bf2(this as *mut __Cr___optional_move_assign_base_function_fn_0_6b195, p1 as *const __Cr___optional_move_assign_base_function_fn_0_6b195);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_4585c(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_6b195::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_f8f3b(this as *mut __Cr___optional_move_assign_base_function_fn_0_6b195, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_6b195);
    }
}

impl __Cr_optional_function_fn_77e64 {
    #[inline]
    pub unsafe fn __Cr_dtor_4cf03(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_126d3::__Cr_dtor_ee6bb(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_126d3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_4e65e(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_126d3::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_5c5f2(this as *mut __Cr___optional_move_assign_base_function_fn_0_126d3, p1 as *const __Cr___optional_move_assign_base_function_fn_0_126d3);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_85b79(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_126d3::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_a9297(this as *mut __Cr___optional_move_assign_base_function_fn_0_126d3, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_126d3);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_01220(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_string>>::__Cr_reset_a4f54(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }
}

impl __Cr_optional_function_fn_dd1ea {
    #[inline]
    pub unsafe fn __Cr_dtor_f9866(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_edbc4::__Cr_dtor_292a5(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_edbc4,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_123d5(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_edbc4::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_0b9f0(this as *mut __Cr___optional_move_assign_base_function_fn_0_edbc4, p1 as *const __Cr___optional_move_assign_base_function_fn_0_edbc4);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_cdf71(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_edbc4::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_5094e(this as *mut __Cr___optional_move_assign_base_function_fn_0_edbc4, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_edbc4);
    }
}

impl __Cr_optional_function_fn_ecb0b {
    #[inline]
    pub unsafe fn __Cr_dtor_e8a98(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f25de::__Cr_dtor_7f2fa(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_f25de,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_925fa(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_f25de::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_e55b5(this as *mut __Cr___optional_move_assign_base_function_fn_0_f25de, p1 as *const __Cr___optional_move_assign_base_function_fn_0_f25de);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_07e36(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f25de::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_73544(this as *mut __Cr___optional_move_assign_base_function_fn_0_f25de, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_f25de);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_2ceaa(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_i32>>::__Cr_reset_cd5d6(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }
}

impl __Cr_optional_function_fn_ec40c {
    #[inline]
    pub unsafe fn __Cr_dtor_fc759(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_dtor_460a7(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e7024(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_dtor_944cd(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_9ff78(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_8a3cb(this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f, p1 as *const __Cr___optional_move_assign_base_function_fn_0_0094f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_f780b(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_b9b88(this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f, p1 as *const __Cr___optional_move_assign_base_function_fn_0_0094f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_891e7(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_de7ef(this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_0094f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_7fd12(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_0094f::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_e00ba(this as *mut __Cr___optional_move_assign_base_function_fn_0_0094f, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_0094f);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_98fcc(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_u8>>::__Cr_reset_b330b(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }
}

impl __Cr_optional_function_fn_75944 {
    #[inline]
    pub unsafe fn __Cr_dtor_2d816(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_7cd99::__Cr_dtor_0a917(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_7cd99,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_96951(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_7cd99::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_332df(this as *mut __Cr___optional_move_assign_base_function_fn_0_7cd99, p1 as *const __Cr___optional_move_assign_base_function_fn_0_7cd99);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_77234(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_7cd99::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_19dc7(this as *mut __Cr___optional_move_assign_base_function_fn_0_7cd99, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_7cd99);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_bdc8a(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<__Cr_function_703b7<*mut vector_vector_u16>>::__Cr_reset_3a3ee(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }
}

impl __Cr_optional_function_fn_bfe17 {
    #[inline]
    pub unsafe fn __Cr_dtor_2ca9d(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f40e3::__Cr_dtor_8a11b(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_f40e3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_8415a(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_f40e3::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_ec63a(this as *mut __Cr___optional_move_assign_base_function_fn_0_f40e3, p1 as *const __Cr___optional_move_assign_base_function_fn_0_f40e3);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_7cfde(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f40e3::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_1b8b7(this as *mut __Cr___optional_move_assign_base_function_fn_0_f40e3, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_f40e3);
    }
}

impl __Cr_optional_function_fn_4b1fc {
    #[inline]
    pub unsafe fn __Cr_dtor_32aad(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_1c2aa::__Cr_dtor_8a04d(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_1c2aa,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_b7ebc(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_1c2aa::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_8d915(this as *mut __Cr___optional_move_assign_base_function_fn_0_1c2aa, p1 as *const __Cr___optional_move_assign_base_function_fn_0_1c2aa);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_0ffd7(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_1c2aa::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_50c57(this as *mut __Cr___optional_move_assign_base_function_fn_0_1c2aa, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_1c2aa);
    }
}

impl __Cr_optional_function_fn_cc838 {
    #[inline]
    pub unsafe fn __Cr_dtor_469f3(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_bec74::__Cr_dtor_dd4aa(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_bec74,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_8c585(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_bec74::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_a40bb(this as *mut __Cr___optional_move_assign_base_function_fn_0_bec74, p1 as *const __Cr___optional_move_assign_base_function_fn_0_bec74);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_da3a3(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_bec74::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_f83c8(this as *mut __Cr___optional_move_assign_base_function_fn_0_bec74, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_bec74);
    }
}

impl __Cr_optional_function_fn_b643f {
    #[inline]
    pub unsafe fn __Cr_dtor_f084e(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_80680::__Cr_dtor_7b78a(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_80680,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_fb160(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_80680::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_81d82(this as *mut __Cr___optional_move_assign_base_function_fn_0_80680, p1 as *const __Cr___optional_move_assign_base_function_fn_0_80680);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_155d9(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_80680::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_f666c(this as *mut __Cr___optional_move_assign_base_function_fn_0_80680, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_80680);
    }
}

impl __Cr_optional_function_fn_968e4 {
    #[inline]
    pub unsafe fn __Cr_dtor_6266f(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f07ac::__Cr_dtor_23904(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_f07ac,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_58b35(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_f07ac::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_aa0c1(this as *mut __Cr___optional_move_assign_base_function_fn_0_f07ac, p1 as *const __Cr___optional_move_assign_base_function_fn_0_f07ac);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_9e7ec(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_f07ac::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_f3f61(this as *mut __Cr___optional_move_assign_base_function_fn_0_f07ac, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_f07ac);
    }
}

impl __Cr_optional_function_fn_2e6a5 {
    #[inline]
    pub unsafe fn __Cr_dtor_1f91d(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_49beb::__Cr_dtor_1269a(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_49beb,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_012f9(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_49beb::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_0dc0b(this as *mut __Cr___optional_move_assign_base_function_fn_0_49beb, p1 as *const __Cr___optional_move_assign_base_function_fn_0_49beb);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_787a3(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_49beb::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_79650(this as *mut __Cr___optional_move_assign_base_function_fn_0_49beb, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_49beb);
    }
}

impl __Cr_optional_function_fn_c97fa {
    #[inline]
    pub unsafe fn __Cr_dtor_2a209(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_fd59c::__Cr_dtor_1dbb3(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_fd59c,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_232c8(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_fd59c::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_7d255(this as *mut __Cr___optional_move_assign_base_function_fn_0_fd59c, p1 as *const __Cr___optional_move_assign_base_function_fn_0_fd59c);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_3e6dc(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_fd59c::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_70a84(this as *mut __Cr___optional_move_assign_base_function_fn_0_fd59c, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_fd59c);
    }
}

impl __Cr_optional_function_fn_4377c {
    #[inline]
    pub unsafe fn __Cr_dtor_f4f9b(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_a6278::__Cr_dtor_ed1b6(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_a6278,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_62dcf(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_a6278::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_cc1bf(this as *mut __Cr___optional_move_assign_base_function_fn_0_a6278, p1 as *const __Cr___optional_move_assign_base_function_fn_0_a6278);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_b43db(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_a6278::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_73b67(this as *mut __Cr___optional_move_assign_base_function_fn_0_a6278, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_a6278);
    }
}

impl __Cr_optional_function_fn_50f3d {
    #[inline]
    pub unsafe fn __Cr_dtor_7d239(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_a66d8::__Cr_dtor_07e33(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_a66d8,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_d7c2a(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_a66d8::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_94697(this as *mut __Cr___optional_move_assign_base_function_fn_0_a66d8, p1 as *const __Cr___optional_move_assign_base_function_fn_0_a66d8);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_22918(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_a66d8::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_3afc1(this as *mut __Cr___optional_move_assign_base_function_fn_0_a66d8, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_a66d8);
    }
}

impl __Cr_optional_function_fn_d5dcc {
    #[inline]
    pub unsafe fn __Cr_dtor_bbcc5(this: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_412e9::__Cr_dtor_76ce5(
            this as *mut __Cr___optional_move_assign_base_function_fn_0_412e9,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_05d87(this: *mut Self, p1: *const Self) {
        __Cr___optional_move_assign_base_function_fn_0_412e9::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_d7717(this as *mut __Cr___optional_move_assign_base_function_fn_0_412e9, p1 as *const __Cr___optional_move_assign_base_function_fn_0_412e9);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_optional_function_fn_ref_67a9d(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_function_fn_0_412e9::__Cr_ctor___optional_move_assign_base_function_fn_0_ref_6e5d3(this as *mut __Cr___optional_move_assign_base_function_fn_0_412e9, p1 as *mut __Cr___optional_move_assign_base_function_fn_0_412e9);
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>) {
        __Cr_optional_695cf::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_dtor_401a5(this)
    }
}

impl __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_401a5(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::__Cr_dtor_ae6f6(this as *mut __Cr___optional_move_assign_base_a32dd<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
    }

    #[inline]
    pub unsafe fn ctor_list_CopyableAny_ref_0(this: *mut Self, __v: *mut list_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<list_CopyableAny, __optional_move_base_list_CopyableAny_0>::ctor_in_place_t_list_CopyableAny_ref(this as *mut __Cr___optional_move_assign_base_a32dd<list_CopyableAny, __optional_move_base_list_CopyableAny_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_list_CopyableAny_0(this: *mut Self, __args: *mut list_CopyableAny) -> *mut list_CopyableAny {
        __Cr___optional_destruct_base_85709::<list_CopyableAny>::__Cr_reset_faded(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_list_CopyableAny::__Cr___construct_T_163_d8813(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_list_CopyableAny::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >,
    ) {
        __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>) {
        __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>) {
        __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_db77, __optional_move_base_a606> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_db77, __optional_move_base_a606>) {
        __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>,
    ) {
        __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_6dd3, __optional_move_base_193f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>) {
        __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_dtor_3f8bf(this)
    }
}

impl __Cr_optional_695cf<list_6dd3, __optional_move_base_193f> {
    #[inline]
    pub unsafe fn __Cr_dtor_3f8bf(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<list_6dd3, __optional_move_base_193f>::__Cr_dtor_f416f(
            this as *mut __Cr___optional_move_assign_base_a32dd<list_6dd3, __optional_move_base_193f>,
        );
    }

    #[inline]
    pub unsafe fn ctor_6f78(this: *mut Self, __v: *mut list_6dd3) {
        __Cr___optional_move_assign_base_a32dd::<list_6dd3, __optional_move_base_193f>::ctor_in_place_t_list_6dd3_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<list_6dd3, __optional_move_base_193f>,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn emplace_3721(this: *mut Self, __args: *mut list_6dd3) -> *mut list_6dd3 {
        __Cr___optional_destruct_base_85709::<list_6dd3>::__Cr_reset_3d3ef(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_3141::__Cr___construct_T_163_d8813(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_3141::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >,
    ) {
        __Cr_optional_695cf::<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>::__Cr_dtor_ef98e(this)
    }
}

impl __Cr_optional_695cf<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ef98e(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >::__Cr_dtor_961c3(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                list_tuple_string_CopyableAny,
                __optional_move_base_list_tuple_string_CopyableAny_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_81fb(this: *mut Self, __v: *mut list_tuple_string_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<
            list_tuple_string_CopyableAny,
            __optional_move_base_list_tuple_string_CopyableAny_0,
        >::ctor_in_place_t_list_tuple_string_CopyableAny_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                list_tuple_string_CopyableAny,
                __optional_move_base_list_tuple_string_CopyableAny_0,
            >,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_ff33, __optional_move_base_8618> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_ff33, __optional_move_base_8618>) {
        __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>) {
        __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_c7b7, __optional_move_base_a676> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>) {
        __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_dtor_964a3(this)
    }
}

impl __Cr_optional_695cf<list_c7b7, __optional_move_base_a676> {
    #[inline]
    pub unsafe fn __Cr_dtor_964a3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<list_c7b7, __optional_move_base_a676>::__Cr_dtor_48d78(
            this as *mut __Cr___optional_move_assign_base_a32dd<list_c7b7, __optional_move_base_a676>,
        );
    }

    #[inline]
    pub unsafe fn ctor_d080(this: *mut Self, __v: *mut list_c7b7) {
        __Cr___optional_move_assign_base_a32dd::<list_c7b7, __optional_move_base_a676>::ctor_in_place_t_list_c7b7_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<list_c7b7, __optional_move_base_a676>,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn emplace_8fa8(this: *mut Self, __args: *mut list_c7b7) -> *mut list_c7b7 {
        __Cr___optional_destruct_base_85709::<list_c7b7>::__Cr_reset_0a8a4(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_e7a6::__Cr___construct_T_163_d8813(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_e7a6::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_c801, __optional_move_base_6a5a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_c801, __optional_move_base_6a5a>) {
        __Cr_optional_695cf::<list_c801, __optional_move_base_6a5a>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>,
    ) {
        __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_dtor_7e94d(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<list_24c3, __optional_move_base_7014> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<list_24c3, __optional_move_base_7014>) {
        __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_dtor_58509(this)
    }
}

impl __Cr_optional_695cf<list_24c3, __optional_move_base_7014> {
    #[inline]
    pub unsafe fn __Cr_dtor_58509(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<list_24c3, __optional_move_base_7014>::__Cr_dtor_d0c5b(
            this as *mut __Cr___optional_move_assign_base_a32dd<list_24c3, __optional_move_base_7014>,
        );
    }

    #[inline]
    pub unsafe fn ctor_d19e(this: *mut Self, __v: *mut list_24c3) {
        __Cr___optional_move_assign_base_a32dd::<list_24c3, __optional_move_base_7014>::__Cr_ctor_in_place_t_list_24c3_ref_079a3(this as *mut __Cr___optional_move_assign_base_a32dd<list_24c3, __optional_move_base_7014>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_3f38(this: *mut Self, __v: *mut list_24c3) {
        __Cr___optional_move_assign_base_a32dd::<list_24c3, __optional_move_base_7014>::__Cr_ctor_in_place_t_list_24c3_ref_10894(this as *mut __Cr___optional_move_assign_base_a32dd<list_24c3, __optional_move_base_7014>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_8421(this: *mut Self, __args: *mut list_24c3) -> *mut list_24c3 {
        __Cr___optional_destruct_base_85709::<list_24c3>::__Cr_reset_69445(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ac42::__construct_aaf3(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_ac42::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>) {
        __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_dtor_33832(this)
    }
}

impl __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9> {
    #[inline]
    pub unsafe fn __Cr_dtor_33832(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_dtor_29eac(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        );
    }

    #[inline]
    pub unsafe fn new_c68b(__v: *mut tuple_CopyableAny_7dda) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_c0ad7(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_6a27(__v: *mut tuple_CopyableAny_7dda) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_in_place_t_tuple_CopyableAny_7dda_ref_333b3(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_1aa8(this: *mut Self, __args: *mut tuple_CopyableAny_7dda) -> *mut tuple_CopyableAny_7dda {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_7dda>::__Cr_reset_45226(
            this as *mut __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda>,
        );
        __optional_storage_base_48e0::__construct_4235(this as *mut __optional_storage_base_48e0, __args);
        __optional_storage_base_48e0::__Cr___get_724cd(this as *mut __optional_storage_base_48e0)
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>) {
        __Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_dtor_2dec9(this)
    }
}

impl __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3> {
    #[inline]
    pub unsafe fn __Cr_dtor_2dec9(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_dtor_9fece(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
        );
    }

    #[inline]
    pub unsafe fn new_2883(__v: *mut tuple_CopyableAny_aefe) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_ad3c3(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_01e6(__v: *mut tuple_CopyableAny_aefe) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_in_place_t_tuple_CopyableAny_aefe_ref_6b725(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_e8ce(this: *mut Self, __args: *mut tuple_CopyableAny_aefe) -> *mut tuple_CopyableAny_aefe {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_aefe>::__Cr_reset_5bd71(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_de59::__construct_96f5(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_de59::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >,
    ) {
        __Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::__Cr_dtor_d60bb(this)
    }
}

impl __Cr_optional_695cf<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d60bb(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >::__Cr_dtor_54ac6(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn new_6412(__v: *mut tuple_CopyableAny_CopyableAny) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_43e65(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_CopyableAny_0(__v: *mut tuple_CopyableAny_CopyableAny) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                tuple_CopyableAny_CopyableAny,
                __optional_move_base_tuple_CopyableAny_CopyableAny_0,
            >::__Cr_new_in_place_t_tuple_CopyableAny_CopyableAny_ref_0c669(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_tuple_CopyableAny_CopyableAny_0(
        this: *mut Self,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) -> *mut tuple_CopyableAny_CopyableAny {
        __Cr___optional_destruct_base_85709::<tuple_CopyableAny_CopyableAny>::__Cr_reset_d201a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_tuple_CopyableAny_CopyableAny::__construct_tuple_CopyableAny_CopyableAny(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_tuple_CopyableAny_CopyableAny::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl rt::Destroy for optional_tuple_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_tuple_CopyableAny) { optional_tuple_CopyableAny::__Cr_dtor_89ba5(this) }
}

impl optional_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_89ba5(this: *mut Self) {
        __optional_move_assign_base_tuple_CopyableAny_0::__Cr_dtor_aea77(
            this as *mut __optional_move_assign_base_tuple_CopyableAny_0,
        );
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_ref_0(__v: *mut __Cr_tuple_39ed7<CopyableAny>) -> Self {
        Self {
            base: __optional_move_assign_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_faf92(
                in_place, __v,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_tuple_CopyableAny_0(__v: *mut __Cr_tuple_39ed7<CopyableAny>) -> Self {
        Self {
            base: __optional_move_assign_base_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_CopyableAny_ref_06df1(
                in_place, __v,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn emplace_tuple_CopyableAny_0(
        this: *mut Self,
        __args: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) -> *mut __Cr_tuple_39ed7<CopyableAny> {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_reset_19f50(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_tuple_CopyableAny::__construct_tuple_CopyableAny(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_tuple_CopyableAny::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00>) {
        __Cr_optional_695cf::<tuple_b38f, __optional_move_base_df00>::__Cr_dtor_c917c(this)
    }
}

impl __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00> {
    #[inline]
    pub unsafe fn __Cr_dtor_c917c(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_b38f, __optional_move_base_df00>::__Cr_dtor_655cf(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_b38f, __optional_move_base_df00>,
        );
    }

    #[inline]
    pub unsafe fn new_bdbc(__v: *mut tuple_b38f) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_b38f, __optional_move_base_df00>::__Cr_new_in_place_t_tuple_b38f_ref_91124(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_4ed3(__v: *mut tuple_b38f) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_b38f, __optional_move_base_df00>::__Cr_new_in_place_t_tuple_b38f_ref_e106f(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6>) {
        __Cr_optional_695cf::<tuple_1705, __optional_move_base_b5c6>::__Cr_dtor_59373(this)
    }
}

impl __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6> {
    #[inline]
    pub unsafe fn __Cr_dtor_59373(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_1705, __optional_move_base_b5c6>::__Cr_dtor_c16b5(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_1705, __optional_move_base_b5c6>,
        );
    }

    #[inline]
    pub unsafe fn new_1e8c(__v: *mut tuple_1705) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_in_place_t_tuple_1705_ref_9b0b7(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_f50e(__v: *mut tuple_1705) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_in_place_t_tuple_1705_ref_aa779(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c>) {
        __Cr_optional_695cf::<tuple_c20e, __optional_move_base_0b0c>::__Cr_dtor_d3d77(this)
    }
}

impl __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c> {
    #[inline]
    pub unsafe fn __Cr_dtor_d3d77(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_c20e, __optional_move_base_0b0c>::__Cr_dtor_1fdea(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_c20e, __optional_move_base_0b0c>,
        );
    }

    #[inline]
    pub unsafe fn new_e1f4(__v: *mut tuple_c20e) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_in_place_t_tuple_c20e_ref_526a0(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_491a(__v: *mut tuple_c20e) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_in_place_t_tuple_c20e_ref_1aae3(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7>) {
        __Cr_optional_695cf::<tuple_5abf, __optional_move_base_97d7>::__Cr_dtor_8336b(this)
    }
}

impl __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7> {
    #[inline]
    pub unsafe fn __Cr_dtor_8336b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_5abf, __optional_move_base_97d7>::__Cr_dtor_e9042(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_5abf, __optional_move_base_97d7>,
        );
    }

    #[inline]
    pub unsafe fn new_d6b4(__v: *mut tuple_5abf) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_in_place_t_tuple_5abf_ref_0cda7(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_873d(__v: *mut tuple_5abf) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_in_place_t_tuple_5abf_ref_d37e0(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d>) {
        __Cr_optional_695cf::<tuple_8723, __optional_move_base_c03d>::__Cr_dtor_57d8a(this)
    }
}

impl __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d> {
    #[inline]
    pub unsafe fn __Cr_dtor_57d8a(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_8723, __optional_move_base_c03d>::__Cr_dtor_599d4(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_8723, __optional_move_base_c03d>,
        );
    }

    #[inline]
    pub unsafe fn ctor_5835(this: *mut Self, __v: *mut tuple_8723) {
        __Cr___optional_move_assign_base_a32dd::<tuple_8723, __optional_move_base_c03d>::__Cr_ctor_in_place_t_tuple_8723_ref_2a77a(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_8723, __optional_move_base_c03d>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_5cfd(this: *mut Self, __v: *mut tuple_8723) {
        __Cr___optional_move_assign_base_a32dd::<tuple_8723, __optional_move_base_c03d>::__Cr_ctor_in_place_t_tuple_8723_ref_21b80(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_8723, __optional_move_base_c03d>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_292b, __optional_move_base_df65> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_292b, __optional_move_base_df65>) {
        __Cr_optional_695cf::<tuple_292b, __optional_move_base_df65>::__Cr_dtor_37d63(this)
    }
}

impl __Cr_optional_695cf<tuple_292b, __optional_move_base_df65> {
    #[inline]
    pub unsafe fn __Cr_dtor_37d63(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_292b, __optional_move_base_df65>::__Cr_dtor_e4ca2(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_292b, __optional_move_base_df65>,
        );
    }

    #[inline]
    pub unsafe fn new_9387(__v: *mut tuple_292b) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_292b, __optional_move_base_df65>::__Cr_new_in_place_t_tuple_292b_ref_496b6(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_2783(__v: *mut tuple_292b) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_292b, __optional_move_base_df65>::__Cr_new_in_place_t_tuple_292b_ref_46a62(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
    ) {
        __Cr_optional_695cf::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_dtor_5acc9(this)
    }
}

impl __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783> {
    #[inline]
    pub unsafe fn __Cr_dtor_5acc9(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_dtor_f0759(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>);
    }

    #[inline]
    pub unsafe fn ctor_9354(this: *mut Self, __v: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_6dd94(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_d845(this: *mut Self, __v: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_ctor_in_place_t_tuple_ASTNode_CopyableAny_CopyableAn_9bab3(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>, in_place, __v);
    }
}

impl rt::Destroy
    for __Cr_optional_695cf<tuple_i32_i32_vector_u8_bool, __optional_move_base_tuple_i32_i32_vector_u8_bool_0>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >,
    ) {
        __Cr_optional_695cf::<tuple_i32_i32_vector_u8_bool, __optional_move_base_tuple_i32_i32_vector_u8_bool_0>::__Cr_dtor_04ca3(this)
    }
}

impl __Cr_optional_695cf<tuple_i32_i32_vector_u8_bool, __optional_move_base_tuple_i32_i32_vector_u8_bool_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_04ca3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_dtor_7d5ec(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_fb12(this: *mut Self, __v: *const tuple_i32_i32_vector_u8_bool) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_46e36(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_7498(this: *mut Self, __v: *mut tuple_i32_i32_vector_u8_bool) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_i32_i32_vector_u8_bool,
            __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
        >::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_bool_ref_8680c(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool_0(__v: *mut tuple_i32_i32_vector_u8_bool) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                tuple_i32_i32_vector_u8_bool,
                __optional_move_base_tuple_i32_i32_vector_u8_bool_0,
            >::new_in_place_t_tuple_i32_i32_vector_u8_bool_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>,
    ) {
        __Cr_optional_695cf::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_dtor_b0e6b(
            this,
        )
    }
}

impl __Cr_optional_695cf<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_b0e6b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_dtor_f6f87(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_ref_0_tuple_i32_i32_vector_u8_ref_389_9c6e1(
        this: *mut Self,
        __v: *const tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_4ae8e(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_i32_i32_vector_u8_ref_0_tuple_i32_i32_vector_u8_ref_389_2bf46(
        this: *mut Self,
        __v: *mut tuple_i32_i32_vector_u8,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>::__Cr_ctor_in_place_t_tuple_i32_i32_vector_u8_ref_a4e28(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_i32_i32_vector_u8, __optional_move_base_tuple_i32_i32_vector_u8_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_0(__v: *mut tuple_i32_i32_vector_u8) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                tuple_i32_i32_vector_u8,
                __optional_move_base_tuple_i32_i32_vector_u8_0,
            >::new_in_place_t_tuple_i32_i32_vector_u8_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for optional_tuple_list_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_tuple_list_CopyableAny) {
        optional_tuple_list_CopyableAny::__Cr_dtor_17945(this)
    }
}

impl optional_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_17945(this: *mut Self) {
        __optional_move_assign_base_tuple_list_CopyableAny_0::__Cr_dtor_98946(
            this as *mut __optional_move_assign_base_tuple_list_CopyableAny_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_ref_0(this: *mut Self, __v: *mut __Cr_tuple_39ed7<list_CopyableAny>) {
        __optional_move_assign_base_tuple_list_CopyableAny_0::ctor_in_place_t_tuple_list_CopyableAny_ref(
            this as *mut __optional_move_assign_base_tuple_list_CopyableAny_0,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>,
    ) {
        __Cr_optional_695cf::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_dtor_1dd9b(
            this,
        )
    }
}

impl __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_1dd9b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_dtor_bb211(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32_ref_0(this: *mut Self, __v: *mut tuple_list_i32_list_i32) {
        __Cr___optional_move_assign_base_a32dd::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_ce6b0(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32_0(this: *mut Self, __v: *mut tuple_list_i32_list_i32) {
        __Cr___optional_move_assign_base_a32dd::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_ctor_in_place_t_tuple_list_i32_list_i32_ref_db229(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>) {
        __Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::__Cr_dtor_23c94(this)
    }
}

impl __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15> {
    #[inline]
    pub unsafe fn __Cr_dtor_23c94(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_fff1, __optional_move_base_4f15>::__Cr_dtor_302b2(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_fff1, __optional_move_base_4f15>,
        );
    }

    #[inline]
    pub unsafe fn ctor_0fae(this: *mut Self, __v: *mut tuple_fff1) {
        __Cr___optional_move_assign_base_a32dd::<tuple_fff1, __optional_move_base_4f15>::__Cr_ctor_in_place_t_tuple_fff1_ref_a1b4f(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_fff1, __optional_move_base_4f15>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_c9a7(this: *mut Self, __v: *mut tuple_fff1) {
        __Cr___optional_move_assign_base_a32dd::<tuple_fff1, __optional_move_base_4f15>::__Cr_ctor_in_place_t_tuple_fff1_ref_8c151(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_fff1, __optional_move_base_4f15>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_9f9f(this: *mut Self, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
        __Cr___optional_destruct_base_85709::<tuple_fff1>::__Cr_reset_da821(
            this as *mut __Cr___optional_destruct_base_85709<tuple_fff1>,
        );
        __optional_storage_base_977b::__construct_ca23(this as *mut __optional_storage_base_977b, __args);
        __optional_storage_base_977b::__Cr___get_724cd(this as *mut __optional_storage_base_977b)
    }
}

impl rt::Destroy for optional_720b {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_720b) { optional_720b::__Cr_dtor_c702c(this) }
}

impl optional_720b {
    #[inline]
    pub unsafe fn __Cr_dtor_c702c(this: *mut Self) {
        __optional_move_assign_base_ad9a::__Cr_dtor_d9172(this as *mut __optional_move_assign_base_ad9a);
    }

    #[inline]
    pub unsafe fn ctor_a875(this: *mut Self, __v: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>) {
        __optional_move_assign_base_ad9a::ctor_in_place_t_tuple_list_tuple_string_CopyableAny_(
            this as *mut __optional_move_assign_base_ad9a,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>) {
        __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_dtor_61c6e(this)
    }
}

impl __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2> {
    #[inline]
    pub unsafe fn __Cr_dtor_61c6e(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_4b37, __optional_move_base_68d2>::__Cr_dtor_b2fd3(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_4b37, __optional_move_base_68d2>,
        );
    }

    #[inline]
    pub unsafe fn ctor_e277(this: *mut Self, __v: *mut tuple_4b37) {
        __Cr___optional_move_assign_base_a32dd::<tuple_4b37, __optional_move_base_68d2>::__Cr_ctor_in_place_t_tuple_4b37_ref_35b91(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_4b37, __optional_move_base_68d2>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_9a36(this: *mut Self, __v: *mut tuple_4b37) {
        __Cr___optional_move_assign_base_a32dd::<tuple_4b37, __optional_move_base_68d2>::__Cr_ctor_in_place_t_tuple_4b37_ref_8272b(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_4b37, __optional_move_base_68d2>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>) {
        __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_dtor_4e636(this)
    }
}

impl __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52> {
    #[inline]
    pub unsafe fn __Cr_dtor_4e636(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_7018, __optional_move_base_ef52>::__Cr_dtor_b4654(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_7018, __optional_move_base_ef52>,
        );
    }

    #[inline]
    pub unsafe fn ctor_d205(this: *mut Self, __v: *mut tuple_7018) {
        __Cr___optional_move_assign_base_a32dd::<tuple_7018, __optional_move_base_ef52>::__Cr_ctor_in_place_t_tuple_7018_ref_4b052(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_7018, __optional_move_base_ef52>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_7b7e(this: *mut Self, __v: *mut tuple_7018) {
        __Cr___optional_move_assign_base_a32dd::<tuple_7018, __optional_move_base_ef52>::__Cr_ctor_in_place_t_tuple_7018_ref_cb4c3(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_7018, __optional_move_base_ef52>, in_place, __v);
    }
}

impl rt::Destroy for optional_2a9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2a9b) { optional_2a9b::__Cr_dtor_8e4cf(this) }
}

impl optional_2a9b {
    #[inline]
    pub unsafe fn __Cr_dtor_8e4cf(this: *mut Self) {
        __optional_move_assign_base_7667::__Cr_dtor_b6195(this as *mut __optional_move_assign_base_7667);
    }

    #[inline]
    pub unsafe fn ctor_2970(this: *mut Self, __v: *mut __Cr_tuple_39ed7<list_c801>) {
        __optional_move_assign_base_7667::ctor_in_place_t_tuple_a178_ref(
            this as *mut __optional_move_assign_base_7667,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>) {
        __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_dtor_91b8b(this)
    }
}

impl __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725> {
    #[inline]
    pub unsafe fn __Cr_dtor_91b8b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_5bd2, __optional_move_base_c725>::__Cr_dtor_bd29c(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_5bd2, __optional_move_base_c725>,
        );
    }

    #[inline]
    pub unsafe fn ctor_a40b(this: *mut Self, __v: *mut tuple_5bd2) {
        __Cr___optional_move_assign_base_a32dd::<tuple_5bd2, __optional_move_base_c725>::__Cr_ctor_in_place_t_tuple_5bd2_ref_0c782(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_5bd2, __optional_move_base_c725>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_ec51(this: *mut Self, __v: *mut tuple_5bd2) {
        __Cr___optional_move_assign_base_a32dd::<tuple_5bd2, __optional_move_base_c725>::__Cr_ctor_in_place_t_tuple_5bd2_ref_b2a77(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_5bd2, __optional_move_base_c725>, in_place, __v);
    }
}

impl rt::Destroy for optional_c6bf {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_c6bf) { optional_c6bf::__Cr_dtor_f0bda(this) }
}

impl optional_c6bf {
    #[inline]
    pub unsafe fn __Cr_dtor_f0bda(this: *mut Self) {
        __optional_move_assign_base_adb3::__Cr_dtor_66249(this as *mut __optional_move_assign_base_adb3);
    }

    #[inline]
    pub unsafe fn ctor_3cc9(this: *mut Self, __v: *mut __Cr_tuple_39ed7<list_24c3>) {
        __optional_move_assign_base_adb3::__Cr_ctor_in_place_t_tuple_44cc_ref_f0848(
            this as *mut __optional_move_assign_base_adb3,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_8551(this: *mut Self, __v: *mut __Cr_tuple_39ed7<list_24c3>) {
        __optional_move_assign_base_adb3::__Cr_ctor_in_place_t_tuple_44cc_ref_9dcf6(
            this as *mut __optional_move_assign_base_adb3,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>,
    ) {
        __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_dtor_f1279(this)
    }
}

impl __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_f1279(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_dtor_29f9e(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny_ref_0(this: *mut Self, __v: *mut tuple_string_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_9ba2f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny_0(this: *mut Self, __v: *mut tuple_string_CopyableAny) {
        __Cr___optional_move_assign_base_a32dd::<
            tuple_string_CopyableAny,
            __optional_move_base_tuple_string_CopyableAny_0,
        >::__Cr_ctor_in_place_t_tuple_string_CopyableAny_ref_bc806(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                tuple_string_CopyableAny,
                __optional_move_base_tuple_string_CopyableAny_0,
            >,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_string_string, __optional_move_base_tuple_string_string_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_string_string, __optional_move_base_tuple_string_string_0>) {
        __Cr_optional_695cf::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_dtor_c4847(this)
    }
}

impl __Cr_optional_695cf<tuple_string_string, __optional_move_base_tuple_string_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c4847(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_dtor_cdd62(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_string_string, __optional_move_base_tuple_string_string_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_string_ref_0_tuple_string_string_ref_389_1726e(
        this: *mut Self,
        __v: *const tuple_string_string,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_9a818(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_string_string, __optional_move_base_tuple_string_string_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_string_ref_0_tuple_string_string_ref_389_e1968(
        this: *mut Self,
        __v: *mut tuple_string_string,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_c82ac(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_string_string, __optional_move_base_tuple_string_string_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_string_0(this: *mut Self, __v: *mut tuple_string_string) {
        __Cr___optional_move_assign_base_a32dd::<tuple_string_string, __optional_move_base_tuple_string_string_0>::__Cr_ctor_in_place_t_tuple_string_string_ref_7ce73(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_string_string, __optional_move_base_tuple_string_string_0>, in_place, __v);
    }
}

impl rt::Destroy for optional_tuple_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_tuple_string) { optional_tuple_string::__Cr_dtor_2d0a7(this) }
}

impl optional_tuple_string {
    #[inline]
    pub unsafe fn __Cr_dtor_2d0a7(this: *mut Self) {
        __optional_move_assign_base_tuple_string_0::__Cr_dtor_fd6a6(
            this as *mut __optional_move_assign_base_tuple_string_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_ref_0_tuple_string_ref_389_65d8b(
        this: *mut Self,
        __v: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_move_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_e6d81(
            this as *mut __optional_move_assign_base_tuple_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_string_ref_0_tuple_string_ref_389_9baa8(
        this: *mut Self,
        __v: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __optional_move_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_0ff05(
            this as *mut __optional_move_assign_base_tuple_string_0,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_0(this: *mut Self, __v: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        __optional_move_assign_base_tuple_string_0::__Cr_ctor_in_place_t_tuple_string_ref_411c0(
            this as *mut __optional_move_assign_base_tuple_string_0,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_8356, __optional_move_base_5320> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_8356, __optional_move_base_5320>) {
        __Cr_optional_695cf::<tuple_8356, __optional_move_base_5320>::__Cr_dtor_33dfc(this)
    }
}

impl __Cr_optional_695cf<tuple_8356, __optional_move_base_5320> {
    #[inline]
    pub unsafe fn __Cr_dtor_33dfc(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_8356, __optional_move_base_5320>::__Cr_dtor_c984e(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_8356, __optional_move_base_5320>,
        );
    }

    #[inline]
    pub unsafe fn new_bec3(__v: *mut tuple_8356) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_8356, __optional_move_base_5320>::__Cr_new_in_place_t_tuple_8356_ref_e7ad4(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_8e2b(__v: *mut tuple_8356) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<tuple_8356, __optional_move_base_5320>::__Cr_new_in_place_t_tuple_8356_ref_bd0cf(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for optional_tuple_tuple_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_tuple_tuple_CopyableAny) {
        optional_tuple_tuple_CopyableAny::__Cr_dtor_1e684(this)
    }
}

impl optional_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn __Cr_dtor_1e684(this: *mut Self) {
        __optional_move_assign_base_tuple_tuple_CopyableAny_0::__Cr_dtor_c818d(
            this as *mut __optional_move_assign_base_tuple_tuple_CopyableAny_0,
        );
    }

    #[inline]
    pub unsafe fn new_tuple_tuple_CopyableAny_ref_0(__v: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>) -> Self {
        Self { base: __optional_move_assign_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_e645c(in_place, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_tuple_tuple_CopyableAny_0(__v: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>) -> Self {
        Self { base: __optional_move_assign_base_tuple_tuple_CopyableAny_0::__Cr_new_in_place_t_tuple_tuple_CopyableAny_ref_6f720(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl rt::Destroy for optional_59f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_59f0) { optional_59f0::__Cr_dtor_e2f4b(this) }
}

impl optional_59f0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e2f4b(this: *mut Self) {
        __optional_move_assign_base_3fb8::__Cr_dtor_56fd1(this as *mut __optional_move_assign_base_3fb8);
    }

    #[inline]
    pub unsafe fn ctor_bf2f(this: *mut Self, __v: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __optional_move_assign_base_3fb8::__Cr_ctor_in_place_t_tuple_59d1_ref_b4e35(
            this as *mut __optional_move_assign_base_3fb8,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn ctor_577a(this: *mut Self, __v: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __optional_move_assign_base_3fb8::__Cr_ctor_in_place_t_tuple_59d1_ref_1290d(
            this as *mut __optional_move_assign_base_3fb8,
            in_place,
            __v,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>) {
        __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_dtor_bc2dd(this)
    }
}

impl __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc2dd(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_d73d, __optional_move_base_0cf0>::__Cr_dtor_1c46f(
            this as *mut __Cr___optional_move_assign_base_a32dd<tuple_d73d, __optional_move_base_0cf0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_f514(this: *mut Self, __v: *mut tuple_d73d) {
        __Cr___optional_move_assign_base_a32dd::<tuple_d73d, __optional_move_base_0cf0>::__Cr_ctor_in_place_t_tuple_d73d_ref_62664(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_d73d, __optional_move_base_0cf0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_682f(this: *mut Self, __v: *mut tuple_d73d) {
        __Cr___optional_move_assign_base_a32dd::<tuple_d73d, __optional_move_base_0cf0>::__Cr_ctor_in_place_t_tuple_d73d_ref_63269(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_d73d, __optional_move_base_0cf0>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>,
    ) {
        __Cr_optional_695cf::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_dtor_ff663(this)
    }
}

impl __Cr_optional_695cf<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ff663(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_dtor_c7c59(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_vector_i32_i32_ref_0_tuple_vector_i32_i32_ref_389_2d81b(
        this: *mut Self,
        __v: *const tuple_vector_i32_i32,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_c7b69(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_tuple_vector_i32_i32_ref_0_tuple_vector_i32_i32_ref_389_f2940(
        this: *mut Self,
        __v: *mut tuple_vector_i32_i32,
    ) {
        __Cr___optional_move_assign_base_a32dd::<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>::__Cr_ctor_in_place_t_tuple_vector_i32_i32_ref_674b1(this as *mut __Cr___optional_move_assign_base_a32dd<tuple_vector_i32_i32, __optional_move_base_tuple_vector_i32_i32_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32_0(__v: *mut tuple_vector_i32_i32) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                tuple_vector_i32_i32,
                __optional_move_base_tuple_vector_i32_i32_0,
            >::new_in_place_t_tuple_vector_i32_i32_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>) {
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_dtor_b120c(this)
    }
}

impl __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d> {
    #[inline]
    pub unsafe fn __Cr_dtor_b120c(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_dtor_8d7d7(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        );
    }

    #[inline]
    pub unsafe fn ctor_9fb4(this: *mut Self, __v: *mut variant_CopyableAny_dc04) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_5b015(this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_dc04, __optional_move_base_ba1d>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_fd41(this: *mut Self, __v: *mut variant_CopyableAny_dc04) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_ctor_in_place_t_variant_CopyableAny_dc04_ref_b5c0b(this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_dc04, __optional_move_base_ba1d>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_b855(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut CopyableAny,
    ) -> *mut variant_CopyableAny_dc04 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::__Cr_reset_e75e7(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8018::__construct_9c59(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_8018::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_f5b0(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut CopyableAny,
    ) -> *mut variant_CopyableAny_dc04 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::__Cr_reset_e75e7(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8018::__construct_a321(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_8018::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_8711(
        this: *mut Self,
        __args: *const in_place_index_t<2>,
        __args_2: *mut CopyableAny,
    ) -> *mut variant_CopyableAny_dc04 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::__Cr_reset_e75e7(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8018::__construct_122a(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_8018::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_bca2(
        this: *mut Self,
        __args: *const in_place_index_t<3>,
        __args_2: *mut CopyableAny,
    ) -> *mut variant_CopyableAny_dc04 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_dc04>::__Cr_reset_e75e7(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8018::__construct_8715(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_8018::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>) {
        __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_dtor_2e1fb(this)
    }
}

impl __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903> {
    #[inline]
    pub unsafe fn __Cr_dtor_2e1fb(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_dtor_1f3c9(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_f486, __optional_move_base_e903>,
        );
    }

    #[inline]
    pub unsafe fn ctor_0e0b(this: *mut Self, __v: *mut variant_CopyableAny_f486) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_e29a7(this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_f486, __optional_move_base_e903>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_a678(this: *mut Self, __v: *mut variant_CopyableAny_f486) {
        __Cr___optional_move_assign_base_a32dd::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_ctor_in_place_t_variant_CopyableAny_f486_ref_c2edb(this as *mut __Cr___optional_move_assign_base_a32dd<variant_CopyableAny_f486, __optional_move_base_e903>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_4d80(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut CopyableAny,
    ) -> *mut variant_CopyableAny_f486 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::__Cr_reset_10540(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_0265::__construct_758a(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_0265::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_c27c(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) -> *mut variant_CopyableAny_f486 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::__Cr_reset_10540(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_0265::__construct_1d94(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_0265::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_0a9d(
        this: *mut Self,
        __args: *const in_place_index_t<2>,
        __args_2: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) -> *mut variant_CopyableAny_f486 {
        __Cr___optional_destruct_base_85709::<variant_CopyableAny_f486>::__Cr_reset_10540(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_0265::__construct_a326(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_0265::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>) {
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_dtor_87fe9(this)
    }
}

impl __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69> {
    #[inline]
    pub unsafe fn __Cr_dtor_87fe9(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_d3fa, __optional_move_base_6f69>::__Cr_dtor_81729(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_d3fa, __optional_move_base_6f69>,
        );
    }

    #[inline]
    pub unsafe fn ctor_be1a(this: *mut Self, __v: *mut variant_d3fa) {
        __Cr___optional_move_assign_base_a32dd::<variant_d3fa, __optional_move_base_6f69>::__Cr_ctor_in_place_t_variant_d3fa_ref_4ee13(this as *mut __Cr___optional_move_assign_base_a32dd<variant_d3fa, __optional_move_base_6f69>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_db0b(this: *mut Self, __v: *mut variant_d3fa) {
        __Cr___optional_move_assign_base_a32dd::<variant_d3fa, __optional_move_base_6f69>::__Cr_ctor_in_place_t_variant_d3fa_ref_fe3cd(this as *mut __Cr___optional_move_assign_base_a32dd<variant_d3fa, __optional_move_base_6f69>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_1e6c(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut ElementOfImplCorpusType,
    ) -> *mut variant_d3fa {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::__Cr_reset_964b5(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2588::__construct_in_place_index_t_0_ref_ElementOfImplCorpusType_(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_2588::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_9c30(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut list_ff33,
    ) -> *mut variant_d3fa {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::__Cr_reset_964b5(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2588::__construct_in_place_index_t_1_ref_list_ff33_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_2588::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_6bb5(
        this: *mut Self,
        __args: *const in_place_index_t<2>,
        __args_2: *mut list_tuple_i8,
    ) -> *mut variant_d3fa {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::__Cr_reset_964b5(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2588::__construct_in_place_index_t_2_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_2588::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_7e5d(
        this: *mut Self,
        __args: *const in_place_index_t<3>,
        __args_2: *mut vector_JsType,
    ) -> *mut variant_d3fa {
        __Cr___optional_destruct_base_85709::<variant_d3fa>::__Cr_reset_964b5(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2588::__construct_in_place_index_t_3_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_2588::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>) {
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_dtor_543a2(this)
    }
}

impl __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988> {
    #[inline]
    pub unsafe fn __Cr_dtor_543a2(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_e1d0, __optional_move_base_0988>::__Cr_dtor_9f36c(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_e1d0, __optional_move_base_0988>,
        );
    }

    #[inline]
    pub unsafe fn ctor_24bd(this: *mut Self, __v: *mut variant_e1d0) {
        __Cr___optional_move_assign_base_a32dd::<variant_e1d0, __optional_move_base_0988>::__Cr_ctor_in_place_t_variant_e1d0_ref_02ce1(this as *mut __Cr___optional_move_assign_base_a32dd<variant_e1d0, __optional_move_base_0988>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_7eac(this: *mut Self, __v: *mut variant_e1d0) {
        __Cr___optional_move_assign_base_a32dd::<variant_e1d0, __optional_move_base_0988>::__Cr_ctor_in_place_t_variant_e1d0_ref_913ce(this as *mut __Cr___optional_move_assign_base_a32dd<variant_e1d0, __optional_move_base_0988>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_6e05(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut ElementOfImplCorpusType,
    ) -> *mut variant_e1d0 {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::__Cr_reset_afc80(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_58c0::__construct_in_place_index_t_0_ref_ElementOfImplCorpusType_(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_58c0::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_3225(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut list_ff33,
    ) -> *mut variant_e1d0 {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::__Cr_reset_afc80(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_58c0::__construct_in_place_index_t_1_ref_list_ff33_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_58c0::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_2528(
        this: *mut Self,
        __args: *const in_place_index_t<2>,
        __args_2: *mut list_tuple_i8,
    ) -> *mut variant_e1d0 {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::__Cr_reset_afc80(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_58c0::__construct_in_place_index_t_2_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_58c0::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_1fbd(
        this: *mut Self,
        __args: *const in_place_index_t<3>,
        __args_2: *mut vector_u16,
    ) -> *mut variant_e1d0 {
        __Cr___optional_destruct_base_85709::<variant_e1d0>::__Cr_reset_afc80(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_58c0::__construct_in_place_index_t_3_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_58c0::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_00fe, __optional_move_base_d603> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>) {
        __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_dtor_173e9(this)
    }
}

impl __Cr_optional_695cf<variant_00fe, __optional_move_base_d603> {
    #[inline]
    pub unsafe fn __Cr_dtor_173e9(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_00fe, __optional_move_base_d603>::__Cr_dtor_8f7fa(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_00fe, __optional_move_base_d603>,
        );
    }

    #[inline]
    pub unsafe fn ctor_b229(this: *mut Self, __v: *mut variant_00fe) {
        __Cr___optional_move_assign_base_a32dd::<variant_00fe, __optional_move_base_d603>::__Cr_ctor_in_place_t_variant_00fe_ref_7df22(this as *mut __Cr___optional_move_assign_base_a32dd<variant_00fe, __optional_move_base_d603>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_a633(this: *mut Self, __v: *mut variant_00fe) {
        __Cr___optional_move_assign_base_a32dd::<variant_00fe, __optional_move_base_d603>::__Cr_ctor_in_place_t_variant_00fe_ref_2d0b4(this as *mut __Cr___optional_move_assign_base_a32dd<variant_00fe, __optional_move_base_d603>, in_place, __v);
    }
}

impl rt::Destroy for __Cr_optional_695cf<variant_37e9, __optional_move_base_b664> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>) {
        __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_dtor_1a5a6(this)
    }
}

impl __Cr_optional_695cf<variant_37e9, __optional_move_base_b664> {
    #[inline]
    pub unsafe fn __Cr_dtor_1a5a6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<variant_37e9, __optional_move_base_b664>::__Cr_dtor_12b6c(
            this as *mut __Cr___optional_move_assign_base_a32dd<variant_37e9, __optional_move_base_b664>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_4e2b1() -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<variant_37e9, __optional_move_base_b664>::__Cr_new_0ec4e(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_f2631(p1: nullopt_t) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<variant_37e9, __optional_move_base_b664>::__Cr_new_0ec4e(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_a8fd(this: *mut Self, __v: *mut variant_37e9) {
        __Cr___optional_move_assign_base_a32dd::<variant_37e9, __optional_move_base_b664>::__Cr_ctor_in_place_t_variant_37e9_ref_28e10(this as *mut __Cr___optional_move_assign_base_a32dd<variant_37e9, __optional_move_base_b664>, in_place, __v);
    }

    #[inline]
    pub unsafe fn ctor_c0a4(this: *mut Self, __v: *mut variant_37e9) {
        __Cr___optional_move_assign_base_a32dd::<variant_37e9, __optional_move_base_b664>::__Cr_ctor_in_place_t_variant_37e9_ref_cf066(this as *mut __Cr___optional_move_assign_base_a32dd<variant_37e9, __optional_move_base_b664>, in_place, __v);
    }

    #[inline]
    pub unsafe fn emplace_bc9f(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut tuple_7018,
    ) -> *mut variant_37e9 {
        __Cr___optional_destruct_base_85709::<variant_37e9>::__Cr_reset_5edb0(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_0411::__construct_b918(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_0411::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_2a16(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut tuple_7018,
    ) -> *mut variant_37e9 {
        __Cr___optional_destruct_base_85709::<variant_37e9>::__Cr_reset_5edb0(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_0411::__construct_547d(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base_0411::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_44aac(this: *mut Self) -> *mut variant_37e9 {
        rt::check!(__optional_storage_base_0411::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_0411::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_709e5(this: *mut Self) -> *mut variant_37e9 {
        rt::check!(__optional_storage_base_0411::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_0411::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_b3ec5(this: *const Self) -> bool {
        __optional_storage_base_0411::has_value(&raw const (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>) {
        __Cr_optional_695cf::<__Cr_vector_Edge_d92ad, __optional_move_base_vector_Edge_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_i32, __optional_move_base_vector_i32_0>) {
        __Cr_optional_695cf::<vector_i32, __optional_move_base_vector_i32_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_string, __optional_move_base_vector_string_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_string, __optional_move_base_vector_string_0>) {
        __Cr_optional_695cf::<vector_string, __optional_move_base_vector_string_0>::__Cr_dtor_66587(this)
    }
}

impl __Cr_optional_695cf<vector_string, __optional_move_base_vector_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_66587(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<vector_string, __optional_move_base_vector_string_0>::__Cr_dtor_881e6(
            this as *mut __Cr___optional_move_assign_base_a32dd<vector_string, __optional_move_base_vector_string_0>,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>) {
        __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_dtor_baffd(this)
    }
}

impl rt::Destroy for __Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>) {
        __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_dtor_baffd(this)
    }
}

impl __Cr_optional_695cf<IsolateWrapper, __optional_move_base_IsolateWrapper_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_87558(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<IsolateWrapper, __optional_move_base_IsolateWrapper_0>::__Cr_dtor_71b20(this as *mut __Cr___optional_move_assign_base_a32dd<IsolateWrapper, __optional_move_base_IsolateWrapper_0>);
    }

    #[inline]
    pub unsafe fn emplace_CountersMode_0(this: *mut Self, __args: *mut CountersMode) -> *mut IsolateWrapper {
        __Cr___optional_destruct_base_85709::<IsolateWrapper>::__Cr_reset_59daf(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_IsolateWrapper::__construct_CountersMode(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_IsolateWrapper::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Ptr) { optional_Ptr::__Cr_dtor_9d160(this) }
}

impl optional_Ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_9d160(this: *mut Self) {
        __optional_move_assign_base_Ptr_0::__Cr_dtor_3d61a(this as *mut __optional_move_assign_base_Ptr_0);
    }

    #[inline]
    pub unsafe fn emplace_Ptr_0(
        this: *mut Self,
        __args: *mut CppGCManaged_Ptr<NativeModule>,
    ) -> *mut CppGCManaged_Ptr<NativeModule> {
        __Cr___optional_destruct_base_85709::<CppGCManaged_Ptr<NativeModule>>::__Cr_reset_44eb9(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_Ptr::__construct_Ptr(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base_Ptr::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<HandleScope, __optional_move_base_HandleScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_bd3fb(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<HandleScope, __optional_move_base_HandleScope_0>::__Cr_dtor_2b4c6(
            this as *mut __Cr___optional_move_assign_base_a32dd<HandleScope, __optional_move_base_HandleScope_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_c93bd(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut HandleScope {
        __Cr___optional_destruct_base_85709::<HandleScope>::__Cr_reset_39bc5(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_HandleScope::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_99828(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_HandleScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_36724(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_dtor_a12ae(this as *mut __Cr___optional_move_assign_base_a32dd<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>);
    }
}

impl rt::Destroy for optional_ZoneVector_CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneVector_CopyAssignable) {
        optional_ZoneVector_CopyAssignable::__Cr_dtor_592e6(this)
    }
}

impl optional_ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_592e6(this: *mut Self) {
        __optional_move_assign_base_ZoneVector_CopyAssignable_0::__Cr_dtor_48444(
            this as *mut __optional_move_assign_base_ZoneVector_CopyAssignable_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_CopyAssignable_Zone_ptr_0(
        this: *mut Self,
        __il: initializer_list<CopyAssignable>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<CopyAssignable> {
        __Cr___optional_destruct_base_85709::<ZoneVector<CopyAssignable>>::__Cr_reset_2dfe1(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_CopyAssignable::__construct_b709(
            &raw mut (*this).base.base.base.base.base,
            __il,
            *__args,
        );
        __optional_storage_base_ZoneVector_CopyAssignable::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_ZoneVector_MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneVector_MoveAssignable) {
        optional_ZoneVector_MoveAssignable::__Cr_dtor_abd62(this)
    }
}

impl optional_ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_abd62(this: *mut Self) {
        __optional_move_assign_base_ZoneVector_MoveAssignable_0::__Cr_dtor_05ad3(
            this as *mut __optional_move_assign_base_ZoneVector_MoveAssignable_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_MoveAssignable_Zone_ptr_0(
        this: *mut Self,
        __il: initializer_list<MoveAssignable>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<MoveAssignable> {
        __Cr___optional_destruct_base_85709::<ZoneVector<MoveAssignable>>::__Cr_reset_d4347(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_MoveAssignable::__construct_8629(
            &raw mut (*this).base.base.base.base.base,
            __il,
            *__args,
        );
        __optional_storage_base_ZoneVector_MoveAssignable::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_ZoneVector_NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneVector_NotAssignable) {
        optional_ZoneVector_NotAssignable::__Cr_dtor_d3513(this)
    }
}

impl optional_ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn __Cr_dtor_d3513(this: *mut Self) {
        __optional_move_assign_base_ZoneVector_NotAssignable_0::__Cr_dtor_cf236(
            this as *mut __optional_move_assign_base_ZoneVector_NotAssignable_0,
        );
    }

    #[inline]
    pub unsafe fn emplace_NotAssignable_Zone_ptr_0(
        this: *mut Self,
        __il: initializer_list<NotAssignable>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<NotAssignable> {
        __Cr___optional_destruct_base_85709::<ZoneVector<NotAssignable>>::__Cr_reset_6ceb6(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_NotAssignable::__construct_88d8(
            &raw mut (*this).base.base.base.base.base,
            __il,
            *__args,
        );
        __optional_storage_base_ZoneVector_NotAssignable::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_ZoneVector_Trivial {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ZoneVector_Trivial) { optional_ZoneVector_Trivial::__Cr_dtor_c5995(this) }
}

impl rt::Destroy for optional_9d66 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_9d66) { optional_9d66::__Cr_dtor_34d33(this) }
}

impl optional_9d66 {
    #[inline]
    pub unsafe fn __Cr_dtor_34d33(this: *mut Self) {
        __optional_move_assign_base_cb29::__Cr_dtor_f58d0(this as *mut __optional_move_assign_base_cb29);
    }

    #[inline]
    pub unsafe fn emplace_c7f3(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_edd0,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_edd0> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_edd0>>::__Cr_reset_46b27(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_bdab::__construct_890b(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_bdab::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_3bdb {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_3bdb) { optional_3bdb::__Cr_dtor_075dc(this) }
}

impl optional_3bdb {
    #[inline]
    pub unsafe fn __Cr_dtor_075dc(this: *mut Self) {
        __optional_move_assign_base_76bf::__Cr_dtor_54319(this as *mut __optional_move_assign_base_76bf);
    }

    #[inline]
    pub unsafe fn emplace_4019(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_d67f,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_d67f> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_d67f>>::__Cr_reset_7f991(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_c970::__construct_480a(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_c970::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_e311 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_e311) { optional_e311::__Cr_dtor_9c447(this) }
}

impl optional_e311 {
    #[inline]
    pub unsafe fn __Cr_dtor_9c447(this: *mut Self) {
        __optional_move_assign_base_df90::__Cr_dtor_f3987(this as *mut __optional_move_assign_base_df90);
    }

    #[inline]
    pub unsafe fn emplace_31b5(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_1320,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_1320> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_1320>>::__Cr_reset_fb6eb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_5eee::__construct_d5f6(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_5eee::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_5e01 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_5e01) { optional_5e01::__Cr_dtor_34e31(this) }
}

impl optional_5e01 {
    #[inline]
    pub unsafe fn __Cr_dtor_34e31(this: *mut Self) {
        __optional_move_assign_base_01dc::__Cr_dtor_ab9c8(this as *mut __optional_move_assign_base_01dc);
    }

    #[inline]
    pub unsafe fn emplace_1d02(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_7f3a,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_7f3a> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>::__Cr_reset_85cb9(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_2c9d::__construct_441c(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_2c9d::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_d6a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_d6a1) { optional_d6a1::__Cr_dtor_cb77a(this) }
}

impl optional_d6a1 {
    #[inline]
    pub unsafe fn __Cr_dtor_cb77a(this: *mut Self) {
        __optional_move_assign_base_e2f4::__Cr_dtor_033cb(this as *mut __optional_move_assign_base_e2f4);
    }

    #[inline]
    pub unsafe fn emplace_9660(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_f472,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_f472> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_f472>>::__Cr_reset_eea38(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_bb49::__construct_ff9d(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_bb49::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_a01f {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_a01f) { optional_a01f::__Cr_dtor_efac0(this) }
}

impl optional_a01f {
    #[inline]
    pub unsafe fn __Cr_dtor_efac0(this: *mut Self) {
        __optional_move_assign_base_d263::__Cr_dtor_671b7(this as *mut __optional_move_assign_base_d263);
    }

    #[inline]
    pub unsafe fn emplace_9a71(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_accf,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_accf> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_accf>>::__Cr_reset_56220(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_a543::__construct_5593(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_a543::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_62c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_62c6) { optional_62c6::__Cr_dtor_41a69(this) }
}

impl optional_62c6 {
    #[inline]
    pub unsafe fn __Cr_dtor_41a69(this: *mut Self) {
        __optional_move_assign_base_1a10::__Cr_dtor_a1e55(this as *mut __optional_move_assign_base_1a10);
    }

    #[inline]
    pub unsafe fn emplace_afeb(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_fe30,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_fe30> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_fe30>>::__Cr_reset_1568a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_94cd::__construct_c6c2(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_94cd::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_ef67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_ef67) { optional_ef67::__Cr_dtor_47c83(this) }
}

impl optional_ef67 {
    #[inline]
    pub unsafe fn __Cr_dtor_47c83(this: *mut Self) {
        __optional_move_assign_base_709d::__Cr_dtor_b8e46(this as *mut __optional_move_assign_base_709d);
    }

    #[inline]
    pub unsafe fn emplace_738d(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_LoopPeelingReducer,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>::__Cr_reset_fec07(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_cb9a::__construct_b50f(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_cb9a::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_cdad {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_cdad) { optional_cdad::__Cr_dtor_ea6eb(this) }
}

impl optional_cdad {
    #[inline]
    pub unsafe fn __Cr_dtor_ea6eb(this: *mut Self) {
        __optional_move_assign_base_30da::__Cr_dtor_b48b8(this as *mut __optional_move_assign_base_30da);
    }

    #[inline]
    pub unsafe fn emplace_9f84(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_04bb,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_04bb> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_04bb>>::__Cr_reset_8e41b(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_f2ae::__construct_4f1e(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_f2ae::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_4b5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_4b5b) { optional_4b5b::__Cr_dtor_625c0(this) }
}

impl optional_4b5b {
    #[inline]
    pub unsafe fn __Cr_dtor_625c0(this: *mut Self) {
        __optional_move_assign_base_49fb::__Cr_dtor_3cfbd(this as *mut __optional_move_assign_base_49fb);
    }

    #[inline]
    pub unsafe fn emplace_a9fe(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_01e4,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_01e4> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_01e4>>::__Cr_reset_827b9(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_5e5a::__construct_c37c(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_5e5a::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_74a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_74a2) { optional_74a2::__Cr_dtor_8e4a7(this) }
}

impl optional_74a2 {
    #[inline]
    pub unsafe fn __Cr_dtor_8e4a7(this: *mut Self) {
        __optional_move_assign_base_55de::__Cr_dtor_d01cf(this as *mut __optional_move_assign_base_55de);
    }

    #[inline]
    pub unsafe fn emplace_9ebf(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_4f84,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_4f84> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_4f84>>::__Cr_reset_c315f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_9025::__construct_64bb(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_9025::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_724d {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_724d) { optional_724d::__Cr_dtor_6f893(this) }
}

impl optional_724d {
    #[inline]
    pub unsafe fn __Cr_dtor_6f893(this: *mut Self) {
        __optional_move_assign_base_6b1f::__Cr_dtor_b3c81(this as *mut __optional_move_assign_base_6b1f);
    }

    #[inline]
    pub unsafe fn emplace_c4fd(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_79d5,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_79d5> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_79d5>>::__Cr_reset_1608a(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_4445::__construct_9372(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_4445::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_4a45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_4a45) { optional_4a45::__Cr_dtor_1f7df(this) }
}

impl optional_4a45 {
    #[inline]
    pub unsafe fn __Cr_dtor_1f7df(this: *mut Self) {
        __optional_move_assign_base_dafe::__Cr_dtor_2a04d(this as *mut __optional_move_assign_base_dafe);
    }

    #[inline]
    pub unsafe fn emplace_6d5f(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_f4d1,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_f4d1> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>::__Cr_reset_0577d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_08e8::__construct_ce48(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_08e8::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_b87e {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_b87e) { optional_b87e::__Cr_dtor_ff846(this) }
}

impl optional_b87e {
    #[inline]
    pub unsafe fn __Cr_dtor_ff846(this: *mut Self) {
        __optional_move_assign_base_97b9::__Cr_dtor_e8ff2(this as *mut __optional_move_assign_base_97b9);
    }

    #[inline]
    pub unsafe fn emplace_f193(
        this: *mut Self,
        __args: *mut Assembler_GraphVisitor_d259,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<Assembler_GraphVisitor_d259> {
        __Cr___optional_destruct_base_85709::<CatchScopeImpl<Assembler_GraphVisitor_d259>>::__Cr_reset_70712(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_8493::__construct_c9d8(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base_8493::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>) {
        __Cr_optional_695cf::<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>::__Cr_dtor_23c8a(this)
    }
}

impl __Cr_optional_695cf<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_23c8a(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>::__Cr_dtor_611fc(this as *mut __Cr___optional_move_assign_base_a32dd<CodeSpaceWriteScope, __optional_move_base_CodeSpaceWriteScope_0>);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_0_467_90ef3(this: *mut Self) -> *mut CodeSpaceWriteScope {
        __Cr___optional_destruct_base_85709::<CodeSpaceWriteScope>::__Cr_reset_0bada(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_CodeSpaceWriteScope::__Cr___construct_163_00994(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base_CodeSpaceWriteScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn ctor_optional_DictionaryEntry_vector_u8_ref(this: *mut Self, p1: *const Self) {
        __optional_move_assign_base_DictionaryEntry_vector_u8_0::ctor___optional_move_assign_base_DictionaryEntry_vector_u8_0_ref(this as *mut __optional_move_assign_base_DictionaryEntry_vector_u8_0, p1 as *const __optional_move_assign_base_DictionaryEntry_vector_u8_0);
    }

    #[inline]
    pub unsafe fn op_assign_DictionaryEntry_vector_u8_ref_0(
        this: *mut Self,
        __v: *const DictionaryEntry<vector_JsType>,
    ) -> *mut Self {
        if __optional_storage_base_DictionaryEntry_vector_u8::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            DictionaryEntry::<vector_JsType>::op_assign_DictionaryEntry_vector_u8_ref(
                __optional_storage_base_DictionaryEntry_vector_u8::__Cr___get_724cd(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base_DictionaryEntry_vector_u8::__construct_DictionaryEntry_vector_u8_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<Span<IRObject>> {
    #[inline]
    pub unsafe fn new_vector_IRObject_ref_0(__v: *const vector_IRObject) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<Span<IRObject>>::new_in_place_t_vector_IRObject_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_15d95<bool> {
    #[inline]
    pub unsafe fn new___bit_reference_vector_bool_1_0(__v: __bit_reference<vector_bool>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<bool>::new_in_place_t___bit_reference_vector_bool_1_ref(
                in_place, __v,
            ),
        }
    }
}

impl __Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0> {
    #[inline]
    pub unsafe fn ctor_9d46(this: *mut Self, __v: *mut list_ElementOfImplCorpusType) {
        __Cr___optional_move_assign_base_a32dd::<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >::ctor_in_place_t_list_ElementOfImplCorpusType_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                list_ElementOfImplCorpusType,
                __optional_move_base_list_ElementOfImplCorpusType_0,
            >,
            in_place,
            __v,
        );
    }
}

impl __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0> {
    #[inline]
    pub unsafe fn ctor_list_i32_ref_0(this: *mut Self, __v: *mut list_i32) {
        __Cr___optional_move_assign_base_a32dd::<list_i32, __optional_move_base_list_i32_0>::ctor_in_place_t_list_i32_ref(this as *mut __Cr___optional_move_assign_base_a32dd<list_i32, __optional_move_base_list_i32_0>, in_place, __v);
    }
}

impl __Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_vector_u8_ref_0_vector_u8_ref_389_f8178(this: *mut Self, __v: *const vector_JsType) {
        __Cr___optional_move_assign_base_a32dd::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_ctor_in_place_t_vector_u8_ref_b9aaa(this as *mut __Cr___optional_move_assign_base_a32dd<vector_JsType, __optional_move_base_vector_u8_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_u8_ref_0_vector_u8_ref_389_f1184(this: *mut Self, __v: *mut vector_JsType) {
        __Cr___optional_move_assign_base_a32dd::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_ctor_in_place_t_vector_u8_ref_eac64(this as *mut __Cr___optional_move_assign_base_a32dd<vector_JsType, __optional_move_base_vector_u8_0>, in_place, __v);
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_d1428(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_7b0d5(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *const __optional_move_assign_base_string_0,
        );
        this
    }

    #[inline]
    pub unsafe fn op_assign_i8_array_ref_0(this: *mut Self, __v: *const [i8; 12]) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::op_assign_i8_ptr(
                __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v as *const i8,
            );
        } else {
            __optional_storage_base_string::__Cr___construct_i8_array_ref_i8_array_ref_163_ec6fe(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_0_string_ref_444_8a336(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_string::__Cr___construct_string_ref_string_ref_163_bf46c(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_string_0(this: *mut Self, __args: *mut basic_string<i8>) -> *mut basic_string<i8> {
        __Cr___optional_destruct_base_85709::<basic_string<i8>>::__Cr_reset_7b03d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_string::__Cr___construct_string_string_ref_163_52ee5(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_string::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_value_or_i8_array_ref_i8_array_ref_const_557_0e1a9(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __v: *const [i8; 14],
    ) {
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                ret,
                __optional_storage_base_string::__Cr___get_const_24041(&raw const (*this).base.base.base.base.base),
            );
        } else {
            <basic_string<i8>>::ctor_0(ret, __v as *const i8, rt::zeroed!(allocator<i8>));
        }
    }
}

impl __Cr_optional_15d95<i32> {
    #[inline]
    pub unsafe fn op_assign_usize_ref_0(this: *mut Self, __v: usize) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr___optional_storage_base_Type_ba89e::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                __v as i32;
        } else {
            __Cr___optional_storage_base_Type_ba89e::__construct_usize_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_string_view {
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_0_string_ref_444_6b75f(
        this: *mut Self,
        __v: *const basic_string<i8>,
    ) -> *mut Self {
        if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base)
        {
            *__optional_storage_base_string_view::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                <basic_string<i8>>::to_string_view(__v);
        } else {
            __optional_storage_base_string_view::__Cr___construct_string_ref_string_ref_163_8a7d1(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<Handle<Object>> {
    #[inline]
    pub unsafe fn op_assign_Handle_String__0(this: *mut Self, __v: Handle<String_>) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_Handle_Object::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                Handle::<Object>::new_T_172::<String_>(__v);
        } else {
            __optional_storage_base_Handle_Object::__construct_Handle_String_(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_695cf<SourceFileMap, __optional_move_base_SourceFileMap_0> {
    #[inline]
    pub unsafe fn __Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_bf580(
        this: *mut Self,
        __v: *mut SourceFileMap,
    ) -> *mut Self {
        if __optional_storage_base_SourceFileMap::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            SourceFileMap::op_assign(
                __optional_storage_base_SourceFileMap::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_SourceFileMap::__Cr___construct_SourceFileMap_ref_SourceFileMap_ref_163_7f273(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<ThreadStackInfo> {
    #[inline]
    pub unsafe fn __Cr_emplace_0_467_8af24(this: *mut Self) -> *mut ThreadStackInfo {
        __Cr___optional_destruct_base_48189::<ThreadStackInfo>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_ThreadStackInfo::__Cr___construct_163_cff29(&raw mut (*this).base.base.base.base.base);
        __optional_storage_base_ThreadStackInfo::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn emplace_in_place_index_t_0_ref_i8_0(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut i8,
    ) -> *mut variant_i8_ElementOfImplCorpusType {
        __Cr___optional_destruct_base_48189::<variant_i8_ElementOfImplCorpusType>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_f9ff::__construct_in_place_index_t_0_ref_i8(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_f9ff::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_985f(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut ElementOfImplCorpusType,
    ) -> *mut variant_i8_ElementOfImplCorpusType {
        __Cr___optional_destruct_base_48189::<variant_i8_ElementOfImplCorpusType>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_f9ff::__construct_0629(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base_f9ff::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
    #[inline]
    pub unsafe fn emplace_468c(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut ElementOfImplCorpusType,
    ) -> *mut variant_ede0 {
        __Cr___optional_destruct_base_48189::<variant_ede0>::reset(
            this as *mut __Cr___optional_destruct_base_48189<variant_ede0>,
        );
        __optional_storage_base_624d::__construct_75a3(this as *mut __optional_storage_base_624d, *__args, *__args_2);
        __optional_storage_base_624d::__Cr___get_96e0b(this as *mut __optional_storage_base_624d)
    }

    #[inline]
    pub unsafe fn emplace_fefe(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut ElementOfImplCorpusType,
    ) -> *mut variant_ede0 {
        __Cr___optional_destruct_base_48189::<variant_ede0>::reset(
            this as *mut __Cr___optional_destruct_base_48189<variant_ede0>,
        );
        __optional_storage_base_624d::__construct_e1f1(this as *mut __optional_storage_base_624d, *__args, *__args_2);
        __optional_storage_base_624d::__Cr___get_96e0b(this as *mut __optional_storage_base_624d)
    }

    #[inline]
    pub unsafe fn emplace_c528(
        this: *mut Self,
        __args: *const in_place_index_t<2>,
        __args_2: *mut tuple_cefd,
    ) -> *mut variant_ede0 {
        __Cr___optional_destruct_base_48189::<variant_ede0>::reset(
            this as *mut __Cr___optional_destruct_base_48189<variant_ede0>,
        );
        __optional_storage_base_624d::__construct_9e09(this as *mut __optional_storage_base_624d, *__args, __args_2);
        __optional_storage_base_624d::__Cr___get_96e0b(this as *mut __optional_storage_base_624d)
    }
}

impl __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
    #[inline]
    pub unsafe fn emplace_5e44(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut __Cr_tuple_39ed7<variant_09ab>,
    ) -> *mut variant_1f78 {
        __Cr___optional_destruct_base_48189::<variant_1f78>::reset(
            this as *mut __Cr___optional_destruct_base_48189<variant_1f78>,
        );
        __optional_storage_base_5d93::__construct_2015(this as *mut __optional_storage_base_5d93, *__args, __args_2);
        __optional_storage_base_5d93::__Cr___get_96e0b(this as *mut __optional_storage_base_5d93)
    }

    #[inline]
    pub unsafe fn emplace_419b(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) -> *mut variant_1f78 {
        __Cr___optional_destruct_base_48189::<variant_1f78>::reset(
            this as *mut __Cr___optional_destruct_base_48189<variant_1f78>,
        );
        __optional_storage_base_5d93::__construct_e886(this as *mut __optional_storage_base_5d93, *__args, *__args_2);
        __optional_storage_base_5d93::__Cr___get_96e0b(this as *mut __optional_storage_base_5d93)
    }
}

impl optional_ZoneVector_Trivial {
    #[inline]
    pub unsafe fn emplace_Trivial_Zone_ptr_0(
        this: *mut Self,
        __il: initializer_list<Trivial>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<Trivial> {
        __Cr___optional_destruct_base_85709::<ZoneVector<Trivial>>::__Cr_reset_b960d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_ZoneVector_Trivial::__construct_b5c9(
            &raw mut (*this).base.base.base.base.base,
            __il,
            *__args,
        );
        __optional_storage_base_ZoneVector_Trivial::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}
