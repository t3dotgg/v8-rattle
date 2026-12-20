// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::imports::{StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__iterator::next::{next___wrap_iter_i8_ptr_0, next___wrap_iter_u8_ptr_0};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_i32, optional_string, optional_usize};
use crate::lib::__vector::vector::vector_string;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Uniform_i32_BitGenRef_ref, Uniform_usize_BitGenRef_ref, Zipf_usize_BitGenRef_ref,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_53e4b;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr, __wrap_iter_u8_ptr, op_eq___wrap_iter_i32_ptr_ref,
    op_eq___wrap_iter_i8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref,
};
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::copies::lib::__tree::{__tree_const_iterator_i32_50d3, op_ne___tree_const_iterator_i32_50d3_ref};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_i32, vector_u8, vector_vector_u16, vector_vector_u8,
};
use crate::src::copies::lib::set::set_i32;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_2293d, __Cr_function_fn_44151, __Cr_function_fn_d075e, op_eq_vector_string,
    op_eq_vector_vector_i32, op_eq_vector_vector_u16, op_eq_vector_vector_u8,
};
use crate::test_::unittests::copies::lib::__iterator::next::{
    next_09d3, next_0d9f, next_2b57, next_38b3, next_3cc6, next_6109, next_7118, next_8d83, next_9c27,
    next___list_iterator_i32_void_ptr_0, next___wrap_iter_ASTNode_ptr_0, next___wrap_iter_i32_ptr_0,
    next___wrap_iter_u16_ptr_0, next_b3d9, next_c3c9, next_e10d, next_e6d2,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ASTNode_ptr, __wrap_iter_const_DriverActionSpec_ptr, __wrap_iter_const_EdgeSpec_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_FuzzBinopOp_ptr, __wrap_iter_const_Module_ptr,
    __wrap_iter_const_RecursionGroup_ptr, __wrap_iter_const_SourceModuleSpec_ptr, __wrap_iter_const_StmtSpec_ptr,
    __wrap_iter_const_SubType_ptr, __wrap_iter_const_SyntheticModuleKind_ptr, __wrap_iter_const_ValType_ptr,
    __wrap_iter_const_Value_ptr, op_eq___wrap_iter_u16_ptr_ref,
};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_function_fn_3a3a3, __Cr___optional_storage_base_function_fn_eb569,
    __Cr___optional_storage_base_function_fn_f2428, __Cr___optional_storage_base_function_fn_ffc03,
    __Cr_optional_function_fn_2e6a5, __Cr_optional_function_fn_4377c, __Cr_optional_function_fn_4b1fc,
    __Cr_optional_function_fn_50f3d, __Cr_optional_function_fn_67f72, __Cr_optional_function_fn_69778,
    __Cr_optional_function_fn_75944, __Cr_optional_function_fn_77e64, __Cr_optional_function_fn_92243,
    __Cr_optional_function_fn_968e4, __Cr_optional_function_fn_b643f, __Cr_optional_function_fn_bfe17,
    __Cr_optional_function_fn_c97fa, __Cr_optional_function_fn_cc838, __Cr_optional_function_fn_d5dcc,
    __Cr_optional_function_fn_dd1ea, __Cr_optional_function_fn_ec40c, __Cr_optional_function_fn_ecb0b,
    __optional_storage_base_DictionaryEntry_string, __optional_storage_base_DictionaryEntry_vector_i32,
    __optional_storage_base_DictionaryEntry_vector_u16, __optional_storage_base_DictionaryEntry_vector_u8,
    optional_18f4, optional_1c55, optional_233b, optional_2562, optional_2e7d, optional_33b6, optional_68f1,
    optional_6b4b, optional_726f, optional_7ca1, optional_91ca, optional_9680, optional_CopyableAny,
    optional_DictionaryEntry_string, optional_DictionaryEntry_vector_i32, optional_DictionaryEntry_vector_u16,
    optional_DictionaryEntry_vector_u8, optional_ElementOfImplCorpusType, optional_Span_const_IRObject, optional_a48c,
    optional_b3f1, optional_e6e0, optional_f4fa, optional_list_CopyableAny, optional_list_ElementOfImplCorpusType,
    optional_list_i32, optional_list_tuple_i8, optional_list_tuple_string_CopyableAny,
    optional_tuple_ElementOfImplCorpusType_u8, optional_tuple_i8, optional_tuple_string_CopyableAny,
    optional_tuple_u8_ElementOfImplCorpusType, optional_vector_i32, optional_vector_u16, optional_vector_u8,
};
use crate::test_::unittests::copies::lib::__utility::pair::{pair_const_string_Value, pair_string_Value};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_ASTNode, vector_DriverActionSpec, vector_EdgeSpec, vector_FieldType,
    vector_FuzzBinopOp, vector_IRObject, vector_Module, vector_RecursionGroup, vector_SourceModuleSpec,
    vector_StmtSpec, vector_SubType, vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::list::{
    __list_const_iterator_1e47, __list_const_iterator_23ee, __list_const_iterator_5fba, __list_const_iterator_86c4,
    __list_const_iterator_CopyableAny_void_ptr, __list_const_iterator_ElementOfImplCorpusType_void_ptr,
    __list_const_iterator_c0c8, __list_const_iterator_c263, __list_const_iterator_d148, __list_const_iterator_efa4,
    __list_const_iterator_f3ad, __list_const_iterator_f75f, __list_const_iterator_i32_void_ptr,
    __list_const_iterator_tuple_i8_void_ptr, __list_iterator_0a15, __list_iterator_199d, __list_iterator_2401,
    __list_iterator_47e2, __list_iterator_8479, __list_iterator_CopyableAny_void_ptr,
    __list_iterator_ElementOfImplCorpusType_void_ptr, __list_iterator_c9d6, __list_iterator_cbf7, __list_iterator_e52d,
    __list_iterator_f661, __list_iterator_fa09, __list_iterator_i32_void_ptr, __list_iterator_tuple_i8_void_ptr,
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType, op_ne, op_ne___list_const_iterator_1e47_ref,
    op_ne___list_const_iterator_23ee_ref, op_ne___list_const_iterator_5fba_ref, op_ne___list_const_iterator_86c4_ref,
    op_ne___list_const_iterator_CopyableAny_void_ptr_ref,
    op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref, op_ne___list_const_iterator_c0c8_ref,
    op_ne___list_const_iterator_c263_ref, op_ne___list_const_iterator_d148_ref, op_ne___list_const_iterator_efa4_ref,
    op_ne___list_const_iterator_f3ad_ref, op_ne___list_const_iterator_f75f_ref,
    op_ne___list_const_iterator_i32_void_ptr_ref, op_ne___list_const_iterator_tuple_i8_void_ptr_ref,
    op_ne___list_iterator_199d_ref, op_ne___list_iterator_2401_ref, op_ne___list_iterator_47e2_ref,
    op_ne___list_iterator_8479_ref, op_ne___list_iterator_CopyableAny_void_ptr_ref,
    op_ne___list_iterator_ElementOfImplCorpusType_void_ptr_ref, op_ne___list_iterator_c9d6_ref,
    op_ne___list_iterator_cbf7_ref, op_ne___list_iterator_e52d_ref, op_ne___list_iterator_f661_ref,
    op_ne___list_iterator_tuple_i8_void_ptr_ref,
};
use crate::test_::unittests::copies::lib::map::{
    __map_const_iterator_7e62, map_string_Value, op_ne___map_const_iterator_7e62_ref,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355_655355;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_usize_usize;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::{
    Span_const_IRObject, Span_const_string, Span_const_vector_i32, Span_const_vector_u16, Span_const_vector_u8,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_59c5, tuple_5bd2, tuple_8365, tuple_ElementOfImplCorpusType_u8, tuple_d73d, tuple_e895, tuple_f893, tuple_i8,
    tuple_string_CopyableAny, tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::variant::variant_37e9;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase_70f3, OperatorBase_90a5, OperatorBase_9d40, OperatorBase_CopyableAny,
    OperatorBase_ElementOfImplCorpusType, OperatorBase_a996, OperatorBase_d81c, OperatorBase_dff0, OperatorBase_f496,
    OperatorBase_i32, OperatorBase_i8, OperatorBase_tuple_ElementOfImplCorpusType_u8, OperatorBase_tuple_i8,
    OperatorBase_tuple_u8_ElementOfImplCorpusType, OperatorBase_u16, OperatorBase_u8,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_00e4, StatusOr_02d2, StatusOr_068a, StatusOr_3c9e, StatusOr_47b1, StatusOr_4c5d, StatusOr_66a2,
    StatusOr_81aa, StatusOr_CopyableAny, StatusOr_ElementOfImplCorpusType, StatusOr_abb4, StatusOr_bae4, StatusOr_bba2,
    StatusOr_bd8f, StatusOr_bec1, StatusOr_cd92, StatusOr_e301, StatusOr_feb7, StatusOr_i32, StatusOr_i8,
    StatusOr_list_CopyableAny, StatusOr_list_ElementOfImplCorpusType, StatusOr_list_tuple_i8, StatusOr_string,
    StatusOr_tuple_ElementOfImplCorpusType_u8, StatusOr_tuple_i8, StatusOr_tuple_u8_ElementOfImplCorpusType,
    StatusOr_u16, StatusOr_u8, StatusOr_vector_i32, StatusOr_vector_u16, StatusOr_vector_u8,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_22b7, AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_i8, ArbitraryImpl_u16, ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    EraseRandomChunk_string, EraseRandomChunk_vector_i32, EraseRandomChunk_vector_u16, EraseRandomChunk_vector_u8,
    InsertRandomChunk_string_i8, InsertRandomChunk_vector_i32_i32, InsertRandomChunk_vector_u16_u16,
    InsertRandomChunk_vector_u8_u8, MemoryDictionaryMutation_string, MemoryDictionaryMutation_vector_i32,
    MemoryDictionaryMutation_vector_u16, MemoryDictionaryMutation_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_FuzzBinopOp, Domain_Module, Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0266, DomainBase_0ed8, DomainBase_1034, DomainBase_1172, DomainBase_1a5a, DomainBase_1dfc,
    DomainBase_1f4d, DomainBase_2aef, DomainBase_5831, DomainBase_5ae9, DomainBase_5dd0, DomainBase_63e2,
    DomainBase_70c2, DomainBase_7676, DomainBase_793b, DomainBase_7e63, DomainBase_83d0, DomainBase_861d,
    DomainBase_8806, DomainBase_8c62, DomainBase_9140, DomainBase_9756, DomainBase_97b8, DomainBase_9fdc,
    DomainBase_ArbitraryImpl_i8_i8, DomainBase_ArbitraryImpl_u16_u16, DomainBase_ArbitraryImpl_u8_u8,
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_b453, DomainBase_b825, DomainBase_c53e,
    DomainBase_c587, DomainBase_ca60, DomainBase_cc43, DomainBase_d883, DomainBase_e71a, DomainBase_e9ab,
    DomainBase_ee10, DomainBase_fff4, domain_implementor_DomainBase_0147_00147,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplCorpusType, ElementOfImpl_SyntheticModuleKind,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{InRangeImpl_i32, InRangeImpl_i8};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042, MapImpl_Lambda_5faa,
    internal_MapImpl_Lambda_InRangeImpl_i8_69b67, internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl_8399;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext_0965, InitTraversalContext_1318, InitTraversalContext_13b0, InitTraversalContext_1a8f,
    InitTraversalContext_2094, InitTraversalContext_234f, InitTraversalContext_252e, InitTraversalContext_2682,
    InitTraversalContext_3c3e, InitTraversalContext_3e62, InitTraversalContext_4243, InitTraversalContext_4274,
    InitTraversalContext_4785, InitTraversalContext_5681, InitTraversalContext_5a64, InitTraversalContext_5df7,
    InitTraversalContext_67f1, InitTraversalContext_687d, InitTraversalContext_788b, InitTraversalContext_842d,
    InitTraversalContext_9755, InitTraversalContext_ArbitraryImpl_i8, InitTraversalContext_ArbitraryImpl_u16,
    InitTraversalContext_ArbitraryImpl_u8, InitTraversalContext_Domain_FuzzBinopOp, InitTraversalContext_Domain_Module,
    InitTraversalContext_Domain_Value, InitTraversalContext_InRangeImpl_i32, InitTraversalContext_InRangeImpl_i8,
    InitTraversalContext_af53, InitTraversalContext_b5e0, InitTraversalContext_bb23, InitTraversalContext_cb86,
    InitTraversalContext_ce8f, InitTraversalContext_d169, InitTraversalContext_d64b, InitTraversalContext_dd4c,
    InitTraversalContext_e1fe, InitTraversalContext_e249, InitTraversalContext_e67d, TraversalContext_02b1,
    TraversalContext_04e5, TraversalContext_0882, TraversalContext_194b, TraversalContext_1e8a, TraversalContext_20ec,
    TraversalContext_4863, TraversalContext_4931, TraversalContext_621a, TraversalContext_6eae, TraversalContext_74b9,
    TraversalContext_9154, TraversalContext_92ca, TraversalContext_9371, TraversalContext_964e, TraversalContext_a930,
    TraversalContext_ae3c, TraversalContext_c2ad, TraversalContext_db76, TraversalContext_fc75,
    domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729,
    domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033,
    domain_implementor_TraversalContext_306f_1306f,
};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::AbortInTest;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    is_vector_v_set_i32, is_vector_v_vector_i32, is_vector_v_vector_u16, is_vector_v_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ChooseOffset, ContainerDictionary_string, ContainerDictionary_vector_i32, ContainerDictionary_vector_u16,
    ContainerDictionary_vector_u8, DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16,
    DictionaryEntry_vector_u8, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    ContainerPrinter_0777, ContainerPrinter_0d2f, ContainerPrinter_25f2, ContainerPrinter_37a4, ContainerPrinter_5806,
    ContainerPrinter_5d9e, ContainerPrinter_66ba, ContainerPrinter_71f7, ContainerPrinter_93d4, ContainerPrinter_b311,
    ContainerPrinter_c091, ContainerPrinter_c77d, ContainerPrinter_c790, ContainerPrinter_d98b, ContainerPrinter_de26,
    ContainerPrinter_e6b8, ContainerPrinter_e6da, ContainerPrinter_f892, StringPrinter,
};

// Used for ChoosePosition();
pub type IncludeEnd = i32;
pub mod include_end {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

// Default maximum size for FuzzTest containers/lists.
pub const kDefaultContainerMaxSize: usize = 5000;

pub static kDefaultContainerMaxSize_: rt::Const<usize> = rt::Const::new(kDefaultContainerMaxSize);

// For cases where the type is a container, choose one of the elements in the
// container.
pub unsafe fn ChoosePosition_list_CopyableAny(
    val: *mut list_CopyableAny,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_CopyableAny_void_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_CopyableAny::size(val).wrapping_add(1)
        } else {
            list_CopyableAny::size(val)
        },
    );
    next_c3c9(list_CopyableAny::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_list_ElementOfImplCorpusType(
    val: *mut list_ElementOfImplCorpusType,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_ElementOfImplCorpusType_void_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_ElementOfImplCorpusType::size(val).wrapping_add(1)
        } else {
            list_ElementOfImplCorpusType::size(val)
        },
    );
    next_b3d9(list_ElementOfImplCorpusType::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_list_i32(
    val: *mut list_i32,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_i32_void_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_i32::size(val).wrapping_add(1) } else { list_i32::size(val) },
    );
    next___list_iterator_i32_void_ptr_0(list_i32::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_list_tuple_i8(
    val: *mut list_tuple_i8,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_tuple_i8_void_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_tuple_i8::size(val).wrapping_add(1)
        } else {
            list_tuple_i8::size(val)
        },
    );
    next_e10d(list_tuple_i8::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_08ee(
    val: *mut list_db77,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_e52d {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_db77::size(val).wrapping_add(1) } else { list_db77::size(val) },
    );
    next_8d83(list_db77::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_d39e(
    val: *mut list_tuple_ElementOfImplCorpusType_u8,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_199d {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_tuple_ElementOfImplCorpusType_u8::size(val).wrapping_add(1)
        } else {
            list_tuple_ElementOfImplCorpusType_u8::size(val)
        },
    );
    next_3cc6(list_tuple_ElementOfImplCorpusType_u8::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_87cf(
    val: *mut list_6dd3,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_cbf7 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_6dd3::size(val).wrapping_add(1) } else { list_6dd3::size(val) },
    );
    next_0d9f(list_6dd3::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_list_tuple_string_CopyableAny(
    val: *mut list_tuple_string_CopyableAny,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_fa09 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_tuple_string_CopyableAny::size(val).wrapping_add(1)
        } else {
            list_tuple_string_CopyableAny::size(val)
        },
    );
    next_7118(list_tuple_string_CopyableAny::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_7d40(
    val: *mut list_ff33,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_0a15 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_ff33::size(val).wrapping_add(1) } else { list_ff33::size(val) },
    );
    next_09d3(list_ff33::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_d1da(
    val: *mut list_98dd,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_2401 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_98dd::size(val).wrapping_add(1) } else { list_98dd::size(val) },
    );
    next_9c27(list_98dd::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_50f8(
    val: *mut list_c7b7,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_8479 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_c7b7::size(val).wrapping_add(1) } else { list_c7b7::size(val) },
    );
    next_38b3(list_c7b7::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_b853(
    val: *mut list_c801,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_47e2 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_c801::size(val).wrapping_add(1) } else { list_c801::size(val) },
    );
    next_2b57(list_c801::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_6088(
    val: *mut list_tuple_u8_ElementOfImplCorpusType,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_c9d6 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            list_tuple_u8_ElementOfImplCorpusType::size(val).wrapping_add(1)
        } else {
            list_tuple_u8_ElementOfImplCorpusType::size(val)
        },
    );
    next_6109(list_tuple_u8_ElementOfImplCorpusType::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_aa1b(
    val: *mut list_24c3,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator_f661 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { list_24c3::size(val).wrapping_add(1) } else { list_24c3::size(val) },
    );
    next_e6d2(list_24c3::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_string(
    val: *mut string,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter_i8_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { string::size(val).wrapping_add(1) } else { string::size(val) },
    );
    next___wrap_iter_i8_ptr_0(string::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_vector_ASTNode(
    val: *mut vector_ASTNode,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter_ASTNode_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            vector_ASTNode::size(val).wrapping_add(1)
        } else {
            vector_ASTNode::size(val)
        },
    );
    next___wrap_iter_ASTNode_ptr_0(vector_ASTNode::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_vector_i32(
    val: *mut vector_i32,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter_i32_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { vector_i32::size(val).wrapping_add(1) } else { vector_i32::size(val) },
    );
    next___wrap_iter_i32_ptr_0(vector_i32::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_vector_u8(
    val: *mut vector_u8,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter_u8_ptr {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes { vector_u8::size(val).wrapping_add(1) } else { vector_u8::size(val) },
    );
    next___wrap_iter_u8_ptr_0(vector_u8::begin(val), i as isize)
}

pub unsafe fn ChoosePosition_vector_u16(
    val: *mut __Cr_vector_u16_afb8d,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    let i = Uniform_usize_BitGenRef_ref(
        &raw mut prng,
        0,
        if include_end == include_end::kYes {
            __Cr_vector_u16_afb8d::size(val).wrapping_add(1)
        } else {
            __Cr_vector_u16_afb8d::size(val)
        },
    );
    next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(val), i as isize)
}

// Common base for container domains. Provides common APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_7ef9 {
    pub base: DomainBase_83d0,
    pub inner_: AggregateOfImpl_22b7,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_67f72,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7ef9_ref_3ac29(this: *mut Self, p1: *const Self) {
        DomainBase_83d0::ctor(this as *mut DomainBase_83d0, p1 as *const DomainBase_83d0);
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_df30e(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_67f72::__Cr_ctor_optional_function_fn_ref_c0db1(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7ef9_ref_440d2(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_83d0) = DomainBase_83d0::new_DomainBase_83d0_ref(p1 as *mut DomainBase_83d0);
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_67f72::__Cr_ctor_optional_function_fn_ref_2f473(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_67f72::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_22b7::dtor(&raw mut (*this).inner_);
        DomainBase_83d0::dtor(this as *mut DomainBase_83d0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_9389 {
    pub base: DomainBase_ee10,
    pub inner_: InRangeImpl_i32,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_69778,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_9389_ref_93fab(this: *mut Self, p1: *const Self) {
        DomainBase_ee10::ctor(this as *mut DomainBase_ee10, p1 as *const DomainBase_ee10);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_e14d0(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_69778::__Cr_ctor_optional_function_fn_ref_2f27d(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_9389_ref_416a3(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_ee10) = DomainBase_ee10::new_DomainBase_ee10_ref(p1 as *mut DomainBase_ee10);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_69778::__Cr_ctor_optional_function_fn_ref_4585c(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_69778::dtor(&raw mut (*this).manual_dict_provider_);
        InRangeImpl_i32::dtor(&raw mut (*this).inner_);
        DomainBase_ee10::dtor(this as *mut DomainBase_ee10);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_80f1 {
    pub base: DomainBase_9fdc,
    pub inner_: ArbitraryImpl_i8,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: ContainerDictionary_string,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: ContainerDictionary_string,
    pub manual_dict_provider_: __Cr_optional_function_fn_77e64,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: ContainerDictionary_string,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_DictionaryEntry_string,
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_80f1_ref_3ea7c(this: *mut Self, p1: *const Self) {
        DomainBase_9fdc::ctor(this as *mut DomainBase_9fdc, p1 as *const DomainBase_9fdc);
        ArbitraryImpl_i8::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary_string::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary_string::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_4e65e(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary_string::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_974f4(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_80f1_ref_80910(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9fdc) = DomainBase_9fdc::new_DomainBase_9fdc_ref(p1 as *mut DomainBase_9fdc);
        (*this).inner_ = ArbitraryImpl_i8::new_ArbitraryImpl_i8_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_85b79(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_aed1f(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_DictionaryEntry_string::dtor(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary_string::dtor(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_77e64::dtor(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary_string::dtor(&raw mut (*this).manual_dict_);
        ContainerDictionary_string::dtor(&raw mut (*this).temporary_dict_);
        ArbitraryImpl_i8::dtor(&raw mut (*this).inner_);
        DomainBase_9fdc::dtor(this as *mut DomainBase_9fdc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_1892 {
    pub base: DomainBase_1034,
    pub inner_: InRangeImpl_i8,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: ContainerDictionary_string,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: ContainerDictionary_string,
    pub manual_dict_provider_: __Cr_optional_function_fn_77e64,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: ContainerDictionary_string,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_DictionaryEntry_string,
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1892_ref_9af84(this: *mut Self, p1: *const Self) {
        DomainBase_1034::ctor(this as *mut DomainBase_1034, p1 as *const DomainBase_1034);
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_24541(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary_string::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary_string::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_4e65e(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary_string::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_974f4(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1892_ref_00ae6(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1034) = DomainBase_1034::new_DomainBase_1034_ref(p1 as *mut DomainBase_1034);
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_77e64::__Cr_ctor_optional_function_fn_ref_85b79(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ =
            ContainerDictionary_string::new_ContainerDictionary_string_ref(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_string::__Cr_ctor_optional_DictionaryEntry_string_ref_aed1f(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_DictionaryEntry_string::dtor(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary_string::dtor(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_77e64::dtor(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary_string::dtor(&raw mut (*this).manual_dict_);
        ContainerDictionary_string::dtor(&raw mut (*this).temporary_dict_);
        InRangeImpl_i8::dtor(&raw mut (*this).inner_);
        DomainBase_1034::dtor(this as *mut DomainBase_1034);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_69ee {
    pub base: DomainBase_5dd0,
    pub inner_: Domain_Value,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_dd1ea,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_69ee_ref_22d68(this: *mut Self, p1: *const Self) {
        DomainBase_5dd0::ctor(this as *mut DomainBase_5dd0, p1 as *const DomainBase_5dd0);
        Domain_Value::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_dd1ea::__Cr_ctor_optional_function_fn_ref_123d5(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_69ee_ref_5ab97(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5dd0) = DomainBase_5dd0::new_DomainBase_5dd0_ref(p1 as *mut DomainBase_5dd0);
        Domain_Value::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_dd1ea::__Cr_ctor_optional_function_fn_ref_cdf71(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_dd1ea::dtor(&raw mut (*this).manual_dict_provider_);
        Domain_Value::dtor(&raw mut (*this).inner_);
        DomainBase_5dd0::dtor(this as *mut DomainBase_5dd0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_1da4 {
    pub base: DomainBase_ca60,
    pub inner_: InRangeImpl_i32,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: ContainerDictionary_vector_i32,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: ContainerDictionary_vector_i32,
    pub manual_dict_provider_: __Cr_optional_function_fn_ecb0b,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: ContainerDictionary_vector_i32,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_DictionaryEntry_vector_i32,
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1da4_ref_10e09(this: *mut Self, p1: *const Self) {
        DomainBase_ca60::ctor(this as *mut DomainBase_ca60, p1 as *const DomainBase_ca60);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_e14d0(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary_vector_i32::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary_vector_i32::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_ecb0b::__Cr_ctor_optional_function_fn_ref_925fa(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary_vector_i32::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_i32::__Cr_ctor_optional_DictionaryEntry_vector_i32_ref_2e909(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_1da4_ref_e2198(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_ca60) = DomainBase_ca60::new_DomainBase_ca60_ref(p1 as *mut DomainBase_ca60);
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ =
            ContainerDictionary_vector_i32::new_ContainerDictionary_vector_i32_ref(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ =
            ContainerDictionary_vector_i32::new_ContainerDictionary_vector_i32_ref(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_ecb0b::__Cr_ctor_optional_function_fn_ref_07e36(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ =
            ContainerDictionary_vector_i32::new_ContainerDictionary_vector_i32_ref(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_i32::__Cr_ctor_optional_DictionaryEntry_vector_i32_ref_0dc27(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_DictionaryEntry_vector_i32::dtor(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary_vector_i32::dtor(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_ecb0b::dtor(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary_vector_i32::dtor(&raw mut (*this).manual_dict_);
        ContainerDictionary_vector_i32::dtor(&raw mut (*this).temporary_dict_);
        InRangeImpl_i32::dtor(&raw mut (*this).inner_);
        DomainBase_ca60::dtor(this as *mut DomainBase_ca60);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_911b {
    pub base: DomainBase_1dfc,
    pub inner_: ArbitraryImpl_u8,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: ContainerDictionary_vector_u8,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: ContainerDictionary_vector_u8,
    pub manual_dict_provider_: __Cr_optional_function_fn_ec40c,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: ContainerDictionary_vector_u8,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_DictionaryEntry_vector_u8,
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_911b_ref_7d24b(this: *mut Self, p1: *const Self) {
        DomainBase_1dfc::ctor(this as *mut DomainBase_1dfc, p1 as *const DomainBase_1dfc);
        ArbitraryImpl_u8::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary_vector_u8::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary_vector_u8::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary_vector_u8::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u8::__Cr_ctor_optional_DictionaryEntry_vector_u8_ref_6f62c(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_911b_ref_4e070(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1dfc) = DomainBase_1dfc::new_DomainBase_1dfc_ref(p1 as *mut DomainBase_1dfc);
        (*this).inner_ = ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ =
            ContainerDictionary_vector_u8::new_ContainerDictionary_vector_u8_ref(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ =
            ContainerDictionary_vector_u8::new_ContainerDictionary_vector_u8_ref(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ =
            ContainerDictionary_vector_u8::new_ContainerDictionary_vector_u8_ref(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u8::__Cr_ctor_optional_DictionaryEntry_vector_u8_ref_37815(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_DictionaryEntry_vector_u8::dtor(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary_vector_u8::dtor(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_ec40c::dtor(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary_vector_u8::dtor(&raw mut (*this).manual_dict_);
        ContainerDictionary_vector_u8::dtor(&raw mut (*this).temporary_dict_);
        ArbitraryImpl_u8::dtor(&raw mut (*this).inner_);
        DomainBase_1dfc::dtor(this as *mut DomainBase_1dfc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_d4a7 {
    pub base: DomainBase_5831,
    pub inner_: internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_ec40c,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d4a7_ref_fd23b(this: *mut Self, p1: *const Self) {
        DomainBase_5831::ctor(this as *mut DomainBase_5831, p1 as *const DomainBase_5831);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_9b115(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d4a7_ref_7ad74(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5831) = DomainBase_5831::new_DomainBase_5831_ref(p1 as *mut DomainBase_5831);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_ec40c::dtor(&raw mut (*this).manual_dict_provider_);
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::dtor(&raw mut (*this).inner_);
        DomainBase_5831::dtor(this as *mut DomainBase_5831);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_128c {
    pub base: DomainBase_70c2,
    pub inner_: MapImpl_Lambda_06ff,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_ec40c,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_128c_ref_dee66(this: *mut Self, p1: *const Self) {
        DomainBase_70c2::ctor(this as *mut DomainBase_70c2, p1 as *const DomainBase_70c2);
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_4b329(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_9ff78(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_128c_ref_6a369(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_70c2) = DomainBase_70c2::new_DomainBase_70c2_ref(p1 as *mut DomainBase_70c2);
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_ec40c::__Cr_ctor_optional_function_fn_ref_891e7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_ec40c::dtor(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_06ff::dtor(&raw mut (*this).inner_);
        DomainBase_70c2::dtor(this as *mut DomainBase_70c2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_c3e7 {
    pub base: DomainBase_c53e,
    pub inner_: ArbitraryImpl_u16,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: ContainerDictionary_vector_u16,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: ContainerDictionary_vector_u16,
    pub manual_dict_provider_: __Cr_optional_function_fn_75944,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: ContainerDictionary_vector_u16,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_DictionaryEntry_vector_u16,
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_c3e7_ref_4a1c5(this: *mut Self, p1: *const Self) {
        DomainBase_c53e::ctor(this as *mut DomainBase_c53e, p1 as *const DomainBase_c53e);
        ArbitraryImpl_u16::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        ContainerDictionary_vector_u16::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        ContainerDictionary_vector_u16::ctor(&raw mut (*this).manual_dict_, &raw const (*p1).manual_dict_);
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        ContainerDictionary_vector_u16::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u16::__Cr_ctor_optional_DictionaryEntry_vector_u16_ref_c46b2(
            &raw mut (*this).permanent_dict_candidate_,
            &raw const (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_c3e7_ref_37253(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_c53e) = DomainBase_c53e::new_DomainBase_c53e_ref(p1 as *mut DomainBase_c53e);
        (*this).inner_ = ArbitraryImpl_u16::new_ArbitraryImpl_u16_ref(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ =
            ContainerDictionary_vector_u16::new_ContainerDictionary_vector_u16_ref(&raw mut (*p1).temporary_dict_);
        (*this).manual_dict_ =
            ContainerDictionary_vector_u16::new_ContainerDictionary_vector_u16_ref(&raw mut (*p1).manual_dict_);
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ =
            ContainerDictionary_vector_u16::new_ContainerDictionary_vector_u16_ref(&raw mut (*p1).permanent_dict_);
        optional_DictionaryEntry_vector_u16::__Cr_ctor_optional_DictionaryEntry_vector_u16_ref_b1fd7(
            &raw mut (*this).permanent_dict_candidate_,
            &raw mut (*p1).permanent_dict_candidate_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_DictionaryEntry_vector_u16::dtor(&raw mut (*this).permanent_dict_candidate_);
        ContainerDictionary_vector_u16::dtor(&raw mut (*this).permanent_dict_);
        __Cr_optional_function_fn_75944::dtor(&raw mut (*this).manual_dict_provider_);
        ContainerDictionary_vector_u16::dtor(&raw mut (*this).manual_dict_);
        ContainerDictionary_vector_u16::dtor(&raw mut (*this).temporary_dict_);
        ArbitraryImpl_u16::dtor(&raw mut (*this).inner_);
        DomainBase_c53e::dtor(this as *mut DomainBase_c53e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_4c38 {
    pub base: DomainBase_b453,
    pub inner_: internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_75944,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c38_ref_5c6fe(this: *mut Self, p1: *const Self) {
        DomainBase_b453::ctor(this as *mut DomainBase_b453, p1 as *const DomainBase_b453);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_8fd4b(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c38_ref_c54c7(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b453) = DomainBase_b453::new_DomainBase_b453_ref(p1 as *mut DomainBase_b453);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_75944::dtor(&raw mut (*this).manual_dict_provider_);
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::dtor(&raw mut (*this).inner_);
        DomainBase_b453::dtor(this as *mut DomainBase_b453);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_0466 {
    pub base: DomainBase_861d,
    pub inner_: MapImpl_Lambda_3ac6,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_75944,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_0466_ref_eb6e9(this: *mut Self, p1: *const Self) {
        DomainBase_861d::ctor(this as *mut DomainBase_861d, p1 as *const DomainBase_861d);
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_d82d2(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_96951(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_0466_ref_0fa5b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_861d) = DomainBase_861d::new_DomainBase_861d_ref(p1 as *mut DomainBase_861d);
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_75944::__Cr_ctor_optional_function_fn_ref_77234(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_75944::dtor(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_3ac6::dtor(&raw mut (*this).inner_);
        DomainBase_861d::dtor(this as *mut DomainBase_861d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_2a4c {
    pub base: DomainBase_0ed8,
    pub inner_: AggregateOfImpl_DriverActionSpec_3f17,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_bfe17,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_2a4c_ref_59463(this: *mut Self, p1: *const Self) {
        DomainBase_0ed8::ctor(this as *mut DomainBase_0ed8, p1 as *const DomainBase_0ed8);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_28ae9(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_bfe17::__Cr_ctor_optional_function_fn_ref_8415a(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_2a4c_ref_f2ed7(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_0ed8) = DomainBase_0ed8::new_DomainBase_0ed8_ref(p1 as *mut DomainBase_0ed8);
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_bfe17::__Cr_ctor_optional_function_fn_ref_7cfde(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_bfe17::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_DriverActionSpec_3f17::dtor(&raw mut (*this).inner_);
        DomainBase_0ed8::dtor(this as *mut DomainBase_0ed8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_89a0 {
    pub base: DomainBase_5ae9,
    pub inner_: AggregateOfImpl_EdgeSpec_1_4dbe,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_4b1fc,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_89a0_ref_7f071(this: *mut Self, p1: *const Self) {
        DomainBase_5ae9::ctor(this as *mut DomainBase_5ae9, p1 as *const DomainBase_5ae9);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_6a482(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4b1fc::__Cr_ctor_optional_function_fn_ref_b7ebc(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_89a0_ref_7145e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5ae9) = DomainBase_5ae9::new_DomainBase_5ae9_ref(p1 as *mut DomainBase_5ae9);
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4b1fc::__Cr_ctor_optional_function_fn_ref_0ffd7(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_4b1fc::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_EdgeSpec_1_4dbe::dtor(&raw mut (*this).inner_);
        DomainBase_5ae9::dtor(this as *mut DomainBase_5ae9);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_db18 {
    pub base: DomainBase_793b,
    pub inner_: AggregateOfImpl_SourceModuleSpec_d111,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_cc838,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_db18_ref_170a6(this: *mut Self, p1: *const Self) {
        DomainBase_793b::ctor(this as *mut DomainBase_793b, p1 as *const DomainBase_793b);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_1272c(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_cc838::__Cr_ctor_optional_function_fn_ref_8c585(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_db18_ref_3900e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_793b) = DomainBase_793b::new_DomainBase_793b_ref(p1 as *mut DomainBase_793b);
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_cc838::__Cr_ctor_optional_function_fn_ref_da3a3(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_cc838::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_SourceModuleSpec_d111::dtor(&raw mut (*this).inner_);
        DomainBase_793b::dtor(this as *mut DomainBase_793b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_72c1 {
    pub base: DomainBase_e9ab,
    pub inner_: AggregateOfImpl_StmtSpec_1_041e,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_b643f,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_72c1_ref_09cf6(this: *mut Self, p1: *const Self) {
        DomainBase_e9ab::ctor(this as *mut DomainBase_e9ab, p1 as *const DomainBase_e9ab);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_83523(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_b643f::__Cr_ctor_optional_function_fn_ref_fb160(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_72c1_ref_63cd2(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e9ab) = DomainBase_e9ab::new_DomainBase_e9ab_ref(p1 as *mut DomainBase_e9ab);
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_b643f::__Cr_ctor_optional_function_fn_ref_155d9(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_b643f::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_StmtSpec_1_041e::dtor(&raw mut (*this).inner_);
        DomainBase_e9ab::dtor(this as *mut DomainBase_e9ab);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_eb73 {
    pub base: DomainBase_e71a,
    pub inner_: ElementOfImpl_SyntheticModuleKind,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_92243,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_eb73_ref_a8348(this: *mut Self, p1: *const Self) {
        DomainBase_e71a::ctor(this as *mut DomainBase_e71a, p1 as *const DomainBase_e71a);
        ElementOfImpl_SyntheticModuleKind::ctor_ElementOfImpl_SyntheticModuleKind_ref(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_92243::__Cr_ctor_optional_function_fn_ref_f780b(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_eb73_ref_c6537(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e71a) = DomainBase_e71a::new_DomainBase_e71a_ref(p1 as *mut DomainBase_e71a);
        (*this).inner_ = ElementOfImpl_SyntheticModuleKind::new(&raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_92243::__Cr_ctor_optional_function_fn_ref_7fd12(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_92243::dtor(&raw mut (*this).manual_dict_provider_);
        ElementOfImpl_SyntheticModuleKind::dtor(&raw mut (*this).inner_);
        DomainBase_e71a::dtor(this as *mut DomainBase_e71a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_d0f4 {
    pub base: domain_implementor_DomainBase_0147_00147,
    pub inner_: Domain_FuzzBinopOp,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_968e4,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d0f4_ref_d834a(this: *mut Self, p1: *const Self) {
        domain_implementor_DomainBase_0147_00147::ctor(
            this as *mut domain_implementor_DomainBase_0147_00147,
            p1 as *const domain_implementor_DomainBase_0147_00147,
        );
        Domain_FuzzBinopOp::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_968e4::__Cr_ctor_optional_function_fn_ref_58b35(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_d0f4_ref_888a4(this: *mut Self, p1: *mut Self) {
        *(this as *mut domain_implementor_DomainBase_0147_00147) =
            domain_implementor_DomainBase_0147_00147::new_DomainBase_0147_ref(
                p1 as *mut domain_implementor_DomainBase_0147_00147,
            );
        Domain_FuzzBinopOp::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_968e4::__Cr_ctor_optional_function_fn_ref_9e7ec(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_968e4::dtor(&raw mut (*this).manual_dict_provider_);
        Domain_FuzzBinopOp::dtor(&raw mut (*this).inner_);
        domain_implementor_DomainBase_0147_00147::dtor(this as *mut domain_implementor_DomainBase_0147_00147);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_806d {
    pub base: DomainBase_fff4,
    pub inner_: AggregateOfImpl_FieldType_1_661c,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_2e6a5,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_806d_ref_2552f(this: *mut Self, p1: *const Self) {
        DomainBase_fff4::ctor(this as *mut DomainBase_fff4, p1 as *const DomainBase_fff4);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_7b8e5(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_2e6a5::__Cr_ctor_optional_function_fn_ref_012f9(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_806d_ref_5b531(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_fff4) = DomainBase_fff4::new_DomainBase_fff4_ref(p1 as *mut DomainBase_fff4);
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_2e6a5::__Cr_ctor_optional_function_fn_ref_787a3(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_2e6a5::dtor(&raw mut (*this).manual_dict_provider_);
        AggregateOfImpl_FieldType_1_661c::dtor(&raw mut (*this).inner_);
        DomainBase_fff4::dtor(this as *mut DomainBase_fff4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_4c63 {
    pub base: DomainBase_8806,
    pub inner_: Domain_Module,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_c97fa,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c63_ref_7c6c7(this: *mut Self, p1: *const Self) {
        DomainBase_8806::ctor(this as *mut DomainBase_8806, p1 as *const DomainBase_8806);
        Domain_Module::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_c97fa::__Cr_ctor_optional_function_fn_ref_232c8(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_4c63_ref_d024e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8806) = DomainBase_8806::new_DomainBase_8806_ref(p1 as *mut DomainBase_8806);
        Domain_Module::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_c97fa::__Cr_ctor_optional_function_fn_ref_3e6dc(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_c97fa::dtor(&raw mut (*this).manual_dict_provider_);
        Domain_Module::dtor(&raw mut (*this).inner_);
        DomainBase_8806::dtor(this as *mut DomainBase_8806);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_7eda {
    pub base: DomainBase_b825,
    pub inner_: OneOfImpl_8399,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_4377c,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7eda_ref_f2dd3(this: *mut Self, p1: *const Self) {
        DomainBase_b825::ctor(this as *mut DomainBase_b825, p1 as *const DomainBase_b825);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_e181f(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4377c::__Cr_ctor_optional_function_fn_ref_62dcf(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_7eda_ref_1658f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b825) = DomainBase_b825::new_DomainBase_b825_ref(p1 as *mut DomainBase_b825);
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_4377c::__Cr_ctor_optional_function_fn_ref_b43db(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_4377c::dtor(&raw mut (*this).manual_dict_provider_);
        OneOfImpl_8399::dtor(&raw mut (*this).inner_);
        DomainBase_b825::dtor(this as *mut DomainBase_b825);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_3ae1 {
    pub base: DomainBase_63e2,
    pub inner_: MapImpl_Lambda_4042,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_50f3d,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3ae1_ref_4160d(this: *mut Self, p1: *const Self) {
        DomainBase_63e2::ctor(this as *mut DomainBase_63e2, p1 as *const DomainBase_63e2);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_ca384(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_50f3d::__Cr_ctor_optional_function_fn_ref_d7c2a(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3ae1_ref_ce040(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_63e2) = DomainBase_63e2::new_DomainBase_63e2_ref(p1 as *mut DomainBase_63e2);
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_50f3d::__Cr_ctor_optional_function_fn_ref_22918(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_50f3d::dtor(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_4042::dtor(&raw mut (*this).inner_);
        DomainBase_63e2::dtor(this as *mut DomainBase_63e2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase_3040 {
    pub base: DomainBase_d883,
    pub inner_: MapImpl_Lambda_5faa,
    // DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size_: usize,
    pub max_size_: optional_usize,
    pub validate_max_size_: bool,
    // Temporary memory dictionary. Collected from tracing the program
    // execution. It will always be empty if no execution_coverage_ is found,
    // for example when running with other fuzzer engines.
    pub temporary_dict_: bool,
    // Dictionary provided by the user. It has the same type requirements as
    // memory dictionaries, but it could be made more general.
    // TODO(JunyangShao): make it more general.
    pub manual_dict_: bool,
    pub manual_dict_provider_: __Cr_optional_function_fn_d5dcc,
    // Permanent memory dictionary. Contains entries upgraded from
    // temporary_dict_. Upgrade happens when a temporary_dict_ entry
    // leads to new coverage.
    pub permanent_dict_: bool,
    // Keep tracks of what temporary_dict_ entry was used in the last dictionary
    // mutation. Will get upgraded into permanent_dict_ if it leads to new
    // coverages.
    pub permanent_dict_candidate_: optional_bool,
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3040_ref_9591f(this: *mut Self, p1: *const Self) {
        DomainBase_d883::ctor(this as *mut DomainBase_d883, p1 as *const DomainBase_d883);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_aae81(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_d5dcc::__Cr_ctor_optional_function_fn_ref_05d87(
            &raw mut (*this).manual_dict_provider_,
            &raw const (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_ContainerOfImplBase_3040_ref_6ce3e(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_d883) = DomainBase_d883::new_DomainBase_d883_ref(p1 as *mut DomainBase_d883);
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).min_size_ = (*p1).min_size_;
        (*this).max_size_ = (*p1).max_size_;
        (*this).validate_max_size_ = (*p1).validate_max_size_;
        (*this).temporary_dict_ = (*p1).temporary_dict_;
        (*this).manual_dict_ = (*p1).manual_dict_;
        __Cr_optional_function_fn_d5dcc::__Cr_ctor_optional_function_fn_ref_67a9d(
            &raw mut (*this).manual_dict_provider_,
            &raw mut (*p1).manual_dict_provider_,
        );
        (*this).permanent_dict_ = (*p1).permanent_dict_;
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_function_fn_d5dcc::dtor(&raw mut (*this).manual_dict_provider_);
        MapImpl_Lambda_5faa::dtor(&raw mut (*this).inner_);
        DomainBase_d883::dtor(this as *mut DomainBase_d883);
    }
}

impl ContainerOfImplBase_9389 {
    // Some container mutation only applies to vector or string types which do
    // not have a custom corpus type.
    pub const is_vector_or_string: bool = !DomainBase_ee10::has_custom_corpus_type && is_vector_v_set_i32;
}

impl ContainerOfImplBase_80f1 {
    pub const is_vector_or_string: bool = !DomainBase_9fdc::has_custom_corpus_type;
}

impl ContainerOfImplBase_1892 {
    pub const is_vector_or_string: bool = !DomainBase_1034::has_custom_corpus_type;
}

impl ContainerOfImplBase_1da4 {
    pub const is_vector_or_string: bool = !DomainBase_ca60::has_custom_corpus_type && is_vector_v_vector_i32;
}

impl ContainerOfImplBase_911b {
    pub const is_vector_or_string: bool = !DomainBase_1dfc::has_custom_corpus_type && is_vector_v_vector_u8;
}

impl ContainerOfImplBase_c3e7 {
    pub const is_vector_or_string: bool = !DomainBase_c53e::has_custom_corpus_type && is_vector_v_vector_u16;
}

impl ContainerOfImplBase_7ef9 {
    // The current implementation of container dictionary only supports
    // vector or string container value_type, whose InnerDomain is
    // an `ArbitraryImpl<T2>` where T2 is an integral type.
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_9389 {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_80f1 {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_1892 {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_69ee {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_1da4 {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_911b {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_d4a7 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_128c {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_c3e7 {
    pub const container_has_memory_dict: bool = Self::is_vector_or_string;
}

impl ContainerOfImplBase_4c38 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_0466 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_2a4c {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_89a0 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_db18 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_72c1 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_eb73 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_d0f4 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_806d {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_4c63 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_7eda {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_3ae1 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_3040 {
    pub const container_has_memory_dict: bool = false;
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut DomainBase_9fdc) = DomainBase_9fdc::new();
        (*this).inner_ = ArbitraryImpl_i8::new();
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary_string::new();
        (*this).manual_dict_ = ContainerDictionary_string::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_77e64::new();
        (*this).permanent_dict_ = ContainerDictionary_string::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_string::new(nullopt);
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut AggregateOfImpl_22b7) {
        *(this as *mut DomainBase_83d0) = DomainBase_83d0::new();
        AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_67f72::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i32) {
        *(this as *mut DomainBase_ee10) = DomainBase_ee10::new();
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_69778::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i8) {
        *(this as *mut DomainBase_1034) = DomainBase_1034::new();
        InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary_string::new();
        (*this).manual_dict_ = ContainerDictionary_string::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_77e64::new();
        (*this).permanent_dict_ = ContainerDictionary_string::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_string::new(nullopt);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_Value) {
        *(this as *mut DomainBase_5dd0) = DomainBase_5dd0::new();
        Domain_Value::ctor(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_dd1ea::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i32) {
        *(this as *mut DomainBase_ca60) = DomainBase_ca60::new();
        InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary_vector_i32::new();
        (*this).manual_dict_ = ContainerDictionary_vector_i32::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ecb0b::new();
        (*this).permanent_dict_ = ContainerDictionary_vector_i32::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_i32::new(nullopt);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut ArbitraryImpl_u8) {
        *(this as *mut DomainBase_1dfc) = DomainBase_1dfc::new();
        (*this).inner_ = ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary_vector_u8::new();
        (*this).manual_dict_ = ContainerDictionary_vector_u8::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::new();
        (*this).permanent_dict_ = ContainerDictionary_vector_u8::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_u8::new(nullopt);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_InRangeImpl_i8(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    ) {
        *(this as *mut DomainBase_5831) = DomainBase_5831::new();
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_06ff) {
        *(this as *mut DomainBase_70c2) = DomainBase_70c2::new();
        MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_ec40c::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut ArbitraryImpl_u16) {
        *(this as *mut DomainBase_c53e) = DomainBase_c53e::new();
        (*this).inner_ = ArbitraryImpl_u16::new_ArbitraryImpl_u16_ref(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = ContainerDictionary_vector_u16::new();
        (*this).manual_dict_ = ContainerDictionary_vector_u16::new();
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::new();
        (*this).permanent_dict_ = ContainerDictionary_vector_u16::new();
        (*this).permanent_dict_candidate_ = optional_DictionaryEntry_vector_u16::new(nullopt);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_InRangeImpl_i8(
        this: *mut Self,
        inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    ) {
        *(this as *mut DomainBase_b453) = DomainBase_b453::new();
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_3ac6) {
        *(this as *mut DomainBase_861d) = DomainBase_861d::new();
        MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_75944::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        inner: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        *(this as *mut DomainBase_0ed8) = DomainBase_0ed8::new();
        AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_bfe17::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_EdgeSpec_1_4dbe(this: *mut Self, inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        *(this as *mut DomainBase_5ae9) = DomainBase_5ae9::new();
        AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_4b1fc::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        inner: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        *(this as *mut DomainBase_793b) = DomainBase_793b::new();
        AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_cc838::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_StmtSpec_1_041e(this: *mut Self, inner: *mut AggregateOfImpl_StmtSpec_1_041e) {
        *(this as *mut DomainBase_e9ab) = DomainBase_e9ab::new();
        AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_b643f::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind(
        this: *mut Self,
        inner: *mut ElementOfImpl_SyntheticModuleKind,
    ) {
        *(this as *mut DomainBase_e71a) = DomainBase_e71a::new();
        (*this).inner_ = ElementOfImpl_SyntheticModuleKind::new(inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_92243::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_FuzzBinopOp) {
        *(this as *mut domain_implementor_DomainBase_0147_00147) = domain_implementor_DomainBase_0147_00147::new();
        Domain_FuzzBinopOp::ctor(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_968e4::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_FieldType_1_661c(this: *mut Self, inner: *mut AggregateOfImpl_FieldType_1_661c) {
        *(this as *mut DomainBase_fff4) = DomainBase_fff4::new();
        AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_2e6a5::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_Module) {
        *(this as *mut DomainBase_8806) = DomainBase_8806::new();
        Domain_Module::ctor(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_c97fa::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut OneOfImpl_8399) {
        *(this as *mut DomainBase_b825) = DomainBase_b825::new();
        OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_4377c::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_4042) {
        *(this as *mut DomainBase_63e2) = DomainBase_63e2::new();
        MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_50f3d::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_5faa) {
        *(this as *mut DomainBase_d883) = DomainBase_d883::new();
        MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(&raw mut (*this).inner_, inner);
        (*this).min_size_ = 0;
        (*this).max_size_ = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        (*this).validate_max_size_ = true;
        (*this).temporary_dict_ = false;
        (*this).manual_dict_ = false;
        (*this).manual_dict_provider_ = __Cr_optional_function_fn_d5dcc::new();
        (*this).permanent_dict_ = false;
        (*this).permanent_dict_candidate_ = optional_bool::new_nullopt_t(nullopt);
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_string_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_string_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_string_CopyableAny::size(val)
                    && list_tuple_string_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_string_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_tuple_string_CopyableAny::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_tuple_string_CopyableAny::size(val) < Self::max_size(this);
        let can_change: bool = list_tuple_string_CopyableAny::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_string_CopyableAny::erase(
                    val,
                    __list_const_iterator_86c4::new(ChoosePosition_list_tuple_string_CopyableAny(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                AssociativeContainerOfImpl_map_string_Value_0029::GrowOne(Self::Self_(this), val, prng);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                AssociativeContainerOfImpl_map_string_Value_0029::MutateElement(
                    Self::Self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_tuple_string_CopyableAny(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_i32::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_i32::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_i32::size(val) && list_i32::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_i32::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_i32::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_i32::size(val) < Self::max_size(this);
        let can_change: bool = list_i32::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_i32::erase(
                    val,
                    __list_const_iterator_i32_void_ptr::new(ChoosePosition_list_i32(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::GrowOne(Self::Self_(this), val, prng);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::MutateElement(
                    Self::Self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_i32(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_string::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > string::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                string::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= string::size(val) && string::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        string::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = string::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && string::size(val) < Self::max_size(this);
        let can_change: bool = string::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_string(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl_i8::Init(&raw mut (*this).inner_, prng);
                InsertRandomChunk_string_i8(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if string::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        string::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(string::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next___wrap_iter_i8_ptr_0(string::begin(val), change_offset as isize);
                let it_end = next___wrap_iter_i8_ptr_0(it_start, changes as isize);
                while !op_eq___wrap_iter_i8_ptr_ref(it_start, it_end) {
                    SequenceContainerOfImplBase_727b::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_727b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next___wrap_iter_i8_ptr_0(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                let mut old_val = rt::room!(string);
                string::__Cr_ctor_string_ref_366d5(&raw mut old_val, val);
                let _old_val = rt::guard(&raw mut old_val);
                let mut mutated = MemoryDictionaryMutation_string(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::GetManualDict(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    string::__Cr_op_assign_string_ref_7549b(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_727b::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_727b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        ChoosePosition_string(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_string::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > string::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                string::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= string::size(val) && string::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        string::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = string::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && string::size(val) < Self::max_size(this);
        let can_change: bool = string::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_string(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = InRangeImpl_i8::Init(&raw mut (*this).inner_, prng);
                InsertRandomChunk_string_i8(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if string::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        string::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(string::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next___wrap_iter_i8_ptr_0(string::begin(val), change_offset as isize);
                let it_end = next___wrap_iter_i8_ptr_0(it_start, changes as isize);
                while !op_eq___wrap_iter_i8_ptr_ref(it_start, it_end) {
                    SequenceContainerOfImplBase_3606::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_3606,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next___wrap_iter_i8_ptr_0(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                let mut old_val = rt::room!(string);
                string::__Cr_ctor_string_ref_366d5(&raw mut old_val, val);
                let _old_val = rt::guard(&raw mut old_val);
                let mut mutated = MemoryDictionaryMutation_string(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::GetManualDict(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    string::__Cr_op_assign_string_ref_7549b(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_3606::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_3606,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        ChoosePosition_string(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change: bool = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase(
                    val,
                    __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_b9c3::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b9c3,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_b9c3::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b9c3,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_CopyableAny(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut vector_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_i32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > vector_i32::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                vector_i32::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= vector_i32::size(val) && vector_i32::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        vector_i32::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = vector_i32::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && vector_i32::size(val) < Self::max_size(this);
        let can_change: bool = vector_i32::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_vector_i32(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = InRangeImpl_i32::Init(&raw mut (*this).inner_, prng);
                InsertRandomChunk_vector_i32_i32(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector_i32::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        vector_i32::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(vector_i32::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next___wrap_iter_i32_ptr_0(vector_i32::begin(val), change_offset as isize);
                let it_end = next___wrap_iter_i32_ptr_0(it_start, changes as isize);
                while !op_eq___wrap_iter_i32_ptr_ref(it_start, it_end) {
                    SequenceContainerOfImplBase_4cf3::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_4cf3,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next___wrap_iter_i32_ptr_0(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                let mut old_val = rt::room!(vector_i32);
                vector_i32::ctor_vector_i32_ref(&raw mut old_val, val);
                let _old_val = rt::guard(&raw mut old_val);
                let mut mutated = MemoryDictionaryMutation_vector_i32(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::GetManualDict(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    vector_i32::__Cr_op_assign_vector_i32_ref_ff64a(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_4cf3::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_4cf3,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        ChoosePosition_vector_i32(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut vector_u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_u8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > vector_u8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                vector_u8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= vector_u8::size(val) && vector_u8::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        vector_u8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = vector_u8::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && vector_u8::size(val) < Self::max_size(this);
        let can_change: bool = vector_u8::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_vector_u8(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl_u8::Init(&raw mut (*this).inner_, prng);
                InsertRandomChunk_vector_u8_u8(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector_u8::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        vector_u8::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset = ChooseOffset(vector_u8::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next___wrap_iter_u8_ptr_0(vector_u8::begin(val), change_offset as isize);
                let it_end = next___wrap_iter_u8_ptr_0(it_start, changes as isize);
                while !op_eq___wrap_iter_u8_ptr_ref(it_start, it_end) {
                    SequenceContainerOfImplBase_d233::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_d233,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next___wrap_iter_u8_ptr_0(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                let mut old_val = rt::room!(vector_u8);
                vector_u8::ctor_vector_u8_ref(&raw mut old_val, val);
                let _old_val = rt::guard(&raw mut old_val);
                let mut mutated = MemoryDictionaryMutation_vector_u8(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::GetManualDict(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    vector_u8::__Cr_op_assign_vector_u8_ref_1d503(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_d233::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_d233,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        ChoosePosition_vector_u8(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_i8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_i8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_i8::size(val)
                    && list_tuple_i8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_i8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_tuple_i8::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_tuple_i8::size(val) < Self::max_size(this);
        let can_change: bool = list_tuple_i8::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_i8::erase(
                    val,
                    __list_const_iterator_tuple_i8_void_ptr::new(ChoosePosition_list_tuple_i8(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_03ff::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_03ff,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_03ff::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_03ff,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_tuple_i8(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_ff33,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ff33::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ff33::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ff33::size(val) && list_ff33::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ff33::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_ff33::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_ff33::size(val) < Self::max_size(this);
        let can_change: bool = list_ff33::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ff33::erase(
                    val,
                    __list_const_iterator_c0c8::new(ChoosePosition_7d40(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_83d6::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_83d6,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_83d6::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_83d6,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_7d40(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut __Cr_vector_u16_afb8d,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_DictionaryEntry_vector_u16::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > __Cr_vector_u16_afb8d::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                __Cr_vector_u16_afb8d::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= __Cr_vector_u16_afb8d::size(val)
                    && __Cr_vector_u16_afb8d::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        __Cr_vector_u16_afb8d::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = __Cr_vector_u16_afb8d::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && __Cr_vector_u16_afb8d::size(val) < Self::max_size(this);
        let can_change: bool = __Cr_vector_u16_afb8d::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                EraseRandomChunk_vector_u16(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                let element_val = ArbitraryImpl_u16::Init(&raw mut (*this).inner_, prng);
                InsertRandomChunk_vector_u16_u16(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if __Cr_vector_u16_afb8d::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(Zipf_usize_BitGenRef_ref(
                        &raw mut prng,
                        __Cr_vector_u16_afb8d::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset =
                    ChooseOffset(__Cr_vector_u16_afb8d::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start =
                    next___wrap_iter_u16_ptr_0(__Cr_vector_u16_afb8d::begin(val), change_offset as isize);
                let it_end = next___wrap_iter_u16_ptr_0(it_start, changes as isize);
                while !op_eq___wrap_iter_u16_ptr_ref(it_start, it_end) {
                    SequenceContainerOfImplBase_311b::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_311b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next___wrap_iter_u16_ptr_0(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is_6 = action == 0;
            action = action.wrapping_sub(1);
            if is_6 {
                let mut old_val = rt::room!(__Cr_vector_u16_afb8d);
                __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut old_val, val);
                let _old_val = rt::guard(&raw mut old_val);
                let mut mutated = MemoryDictionaryMutation_vector_u16(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict_,
                    Self::GetManualDict(this),
                    &raw mut (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t_7, Status);
                    mutated
                        && !Status::ok({
                            Self::ValidateCorpusValue(t_7.p(), this, val);
                            t_7.live()
                        })
                } {
                    __Cr_vector_u16_afb8d::__Cr_op_assign_vector_u16_ref_f2823(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase_311b::MutateElement(
                        Self::Self_(this) as *mut SequenceContainerOfImplBase_311b,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        ChoosePosition_vector_u16(val, include_end::kNo, prng),
                    );
                }
            }
        }
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_i8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_i8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_i8::size(val)
                    && list_tuple_i8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_i8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_tuple_i8::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_tuple_i8::size(val) < Self::max_size(this);
        let can_change: bool = list_tuple_i8::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_i8::erase(
                    val,
                    __list_const_iterator_tuple_i8_void_ptr::new(ChoosePosition_list_tuple_i8(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_5552::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_5552,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_5552::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_5552,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_tuple_i8(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_ff33,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ff33::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ff33::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ff33::size(val) && list_ff33::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ff33::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_ff33::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_ff33::size(val) < Self::max_size(this);
        let can_change: bool = list_ff33::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ff33::erase(
                    val,
                    __list_const_iterator_c0c8::new(ChoosePosition_7d40(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_4f32::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4f32,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_4f32::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4f32,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_7d40(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_tuple_ElementOfImplCorpusType_u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_ElementOfImplCorpusType_u8::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_ElementOfImplCorpusType_u8::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_ElementOfImplCorpusType_u8::size(val)
                    && list_tuple_ElementOfImplCorpusType_u8::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_ElementOfImplCorpusType_u8::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_tuple_ElementOfImplCorpusType_u8::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_tuple_ElementOfImplCorpusType_u8::size(val) < Self::max_size(this);
        let can_change: bool = list_tuple_ElementOfImplCorpusType_u8::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_ElementOfImplCorpusType_u8::erase(
                    val,
                    __list_const_iterator_23ee::new(ChoosePosition_d39e(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_9174::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9174,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_9174::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9174,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_d39e(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_tuple_u8_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_tuple_u8_ElementOfImplCorpusType::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_tuple_u8_ElementOfImplCorpusType::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_tuple_u8_ElementOfImplCorpusType::size(val)
                    && list_tuple_u8_ElementOfImplCorpusType::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_tuple_u8_ElementOfImplCorpusType::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_tuple_u8_ElementOfImplCorpusType::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_tuple_u8_ElementOfImplCorpusType::size(val) < Self::max_size(this);
        let can_change: bool = list_tuple_u8_ElementOfImplCorpusType::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_tuple_u8_ElementOfImplCorpusType::erase(
                    val,
                    __list_const_iterator_d148::new(ChoosePosition_6088(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_4045::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4045,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_4045::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_4045,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_6088(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_6dd3,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_6dd3::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_6dd3::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_6dd3::size(val) && list_6dd3::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_6dd3::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_6dd3::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_6dd3::size(val) < Self::max_size(this);
        let can_change: bool = list_6dd3::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_6dd3::erase(
                    val,
                    __list_const_iterator_1e47::new(ChoosePosition_87cf(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_8cc0::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8cc0,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_8cc0::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8cc0,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_87cf(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_db77,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_db77::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_db77::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_db77::size(val) && list_db77::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_db77::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_db77::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_db77::size(val) < Self::max_size(this);
        let can_change: bool = list_db77::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_db77::erase(
                    val,
                    __list_const_iterator_c263::new(ChoosePosition_08ee(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_3e66::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_3e66,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_3e66::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_3e66,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_08ee(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_ElementOfImplCorpusType::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_ElementOfImplCorpusType::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_ElementOfImplCorpusType::size(val)
                    && list_ElementOfImplCorpusType::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_ElementOfImplCorpusType::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_ElementOfImplCorpusType::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_ElementOfImplCorpusType::size(val) < Self::max_size(this);
        let can_change: bool = list_ElementOfImplCorpusType::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_ElementOfImplCorpusType::erase(
                    val,
                    __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(
                        ChoosePosition_list_ElementOfImplCorpusType(val, include_end::kNo, prng),
                    ),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_af01::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_af01,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_af01::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_af01,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_ElementOfImplCorpusType(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change: bool = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase(
                    val,
                    __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_9b5e::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9b5e,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_9b5e::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_9b5e,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_CopyableAny(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_c801,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_c801::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_c801::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_c801::size(val) && list_c801::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_c801::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_c801::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_c801::size(val) < Self::max_size(this);
        let can_change: bool = list_c801::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_c801::erase(
                    val,
                    __list_const_iterator_efa4::new(ChoosePosition_b853(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_b436::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b436,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_b436::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_b436,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_b853(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_CopyableAny::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_CopyableAny::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_CopyableAny::size(val)
                    && list_CopyableAny::size(val) <= Self::max_size(this))
                {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_CopyableAny::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_CopyableAny::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_CopyableAny::size(val) < Self::max_size(this);
        let can_change: bool = list_CopyableAny::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_CopyableAny::erase(
                    val,
                    __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                        val,
                        include_end::kNo,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_a286::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a286,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_a286::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a286,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_list_CopyableAny(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_24c3,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_24c3::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_24c3::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_24c3::size(val) && list_24c3::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_24c3::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_24c3::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_24c3::size(val) < Self::max_size(this);
        let can_change: bool = list_24c3::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_24c3::erase(
                    val,
                    __list_const_iterator_5fba::new(ChoosePosition_aa1b(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_8242::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8242,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_8242::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_8242,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_aa1b(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_c7b7,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_c7b7::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_c7b7::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_c7b7::size(val) && list_c7b7::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_c7b7::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_c7b7::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_c7b7::size(val) < Self::max_size(this);
        let can_change: bool = list_c7b7::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_c7b7::erase(
                    val,
                    __list_const_iterator_f75f::new(ChoosePosition_50f8(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_a70e::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a70e,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_a70e::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_a70e,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_50f8(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut list_98dd,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_bool::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if Self::min_size(this) > list_98dd::size(val) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_27(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_6(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"Size ".as_ptr() as *const [i8; 6],
                                ),
                                list_98dd::size(val),
                            ),
                            c" is smaller than min size ".as_ptr() as *const [i8; 27],
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t_2, LogMessageFatal);
                if !(Self::min_size(this) <= list_98dd::size(val) && list_98dd::size(val) <= Self::max_size(this)) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                        LogMessage::op_shl_6(
                            LogMessage::op_shl_usize(
                                LogMessage::op_shl_17(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_6(
                                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                            c"Size ".as_ptr() as *const [i8; 6],
                                        ),
                                        list_98dd::size(val),
                                    ),
                                    c" is not between ".as_ptr() as *const [i8; 17],
                                ),
                                Self::min_size(this),
                            ),
                            c" and ".as_ptr() as *const [i8; 6],
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink: bool = list_98dd::size(val) > Self::min_size(this);
        let can_grow: bool = !only_shrink && list_98dd::size(val) < Self::max_size(this);
        let can_change: bool = list_98dd::size(val) != 0;
        let can_use_memory_dict: bool =
            !only_shrink && Self::container_has_memory_dict && can_change && !(*metadata).cmp_tables.is_null();
        let action_count: i32 = (can_shrink as i32)
            .wrapping_add(can_grow as i32)
            .wrapping_add(can_change as i32)
            .wrapping_add(can_use_memory_dict as i32);
        if action_count == 0 {
            return;
        }
        let mut action = Uniform_i32_BitGenRef_ref(&raw mut prng, 0, action_count);
        if can_shrink {
            let is_3 = action == 0;
            action = action.wrapping_sub(1);
            if is_3 {
                list_98dd::erase(
                    val,
                    __list_const_iterator_f3ad::new(ChoosePosition_d1da(val, include_end::kNo, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is_4 = action == 0;
            action = action.wrapping_sub(1);
            if is_4 {
                SequenceContainerOfImplBase_f4b8::GrowOne(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_f4b8,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is_5 = action == 0;
            action = action.wrapping_sub(1);
            if is_5 {
                // If possible, mutate a consecutive chunk.
                SequenceContainerOfImplBase_f4b8::MutateElement(
                    Self::Self_(this) as *mut SequenceContainerOfImplBase_f4b8,
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    ChoosePosition_d1da(val, include_end::kNo, prng),
                );
            }
        }
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_tuple_string_CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_i32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const string,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary_string::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_string::has_value(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary_string::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                ContainerDictionary_string::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_string::op_deref(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_string::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const string,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary_string::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_string::has_value(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary_string::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                ContainerDictionary_string::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_string::op_deref(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_string::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const vector_i32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary_vector_i32::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_i32::has_value(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary_vector_i32::Size(&raw const (*this).permanent_dict_)
                < Self::kPermanentDictMaxSize
            {
                ContainerDictionary_vector_i32::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_i32::op_deref(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_vector_i32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const vector_u8,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary_vector_u8::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_u8::has_value(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary_vector_u8::Size(&raw const (*this).permanent_dict_)
                < Self::kPermanentDictMaxSize
            {
                ContainerDictionary_vector_u8::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_u8::op_deref(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_vector_u8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_tuple_i8,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_ff33,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const __Cr_vector_u16_afb8d,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary_vector_u16::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                val,
                cmp_tables,
            );
            if __optional_storage_base_DictionaryEntry_vector_u16::has_value(
                &raw const (*this).permanent_dict_candidate_.base.base.base.base.base,
            ) && ContainerDictionary_vector_u16::Size(&raw const (*this).permanent_dict_)
                < Self::kPermanentDictMaxSize
            {
                ContainerDictionary_vector_u16::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    optional_DictionaryEntry_vector_u16::op_deref(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_DictionaryEntry_vector_u16::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_tuple_i8,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_ff33,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_tuple_ElementOfImplCorpusType_u8,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_tuple_u8_ElementOfImplCorpusType,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_6dd3,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_db77,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_ElementOfImplCorpusType,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_c801,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_24c3,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_c7b7,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        val: *const list_98dd,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner_` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl ContainerOfImplBase_3ae1 {
    // These are specific for containers only. They are not part of the common
    // Domain API.
    #[inline]
    pub unsafe fn WithSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_SubType_db79 {
        (*this).min_size_ = s;
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8((*this).min_size_);
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_cccd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_4edc {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_StmtSpec_3667 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_0fef {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn WithMinSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_a678 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(!(*this).max_size_.base.base.base.base.base.__Cr_has_value_const_914d6()
                || s <= *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_37(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Minimal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be larger than maximal size ".as_ptr() as *const [i8; 37],
                    ),
                    *optional_usize::__Cr_op_deref_ab5e7(&raw mut (*this).max_size_),
                ));
            }
        }
        (*this).min_size_ = s;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u8_7bbb {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u8_8317 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u16_fd77 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_u16_fa3a {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_cccd {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_4edc {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_vector_StmtSpec_3667 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_0fef {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn WithMaxSize(this: *mut Self, s: usize) -> *mut SequenceContainerOfImpl_a678 {
        {
            rt::temp!(t_1, LogMessageFatal);
            if (*this).min_size_ > s {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_usize(
                    LogMessage::op_shl_38(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_14(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Maximal size ".as_ptr() as *const [i8; 14],
                            ),
                            s,
                        ),
                        c" cannot be smaller than minimal size ".as_ptr() as *const [i8; 38],
                    ),
                    (*this).min_size_,
                ));
            }
        }
        (*this).max_size_ = optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(s);
        (*this).validate_max_size_ = true;
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span_const_string,
    ) -> *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if string::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_65(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry_string);
                let v_3 = t_2.p();
                (*v_3).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_3).value, entry);
                ContainerDictionary_string::AddEntry(&raw mut (*this).manual_dict_, t_2.live());
            }
        }
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span_const_string,
    ) -> *mut SequenceContainerOfImpl_string_InRangeImpl_i8 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if string::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_65(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry_string);
                let v_3 = t_2.p();
                (*v_3).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_3).value, entry);
                ContainerDictionary_string::AddEntry(&raw mut (*this).manual_dict_, t_2.live());
            }
        }
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span_const_vector_i32,
    ) -> *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if vector_i32::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_65(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry_vector_i32);
                let v_3 = t_2.p();
                (*v_3).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                vector_i32::ctor_vector_i32_ref(&raw mut (*v_3).value, entry);
                ContainerDictionary_vector_i32::AddEntry(&raw mut (*this).manual_dict_, t_2.live());
            }
        }
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span_const_vector_u8,
    ) -> *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if vector_u8::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_65(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry_vector_u8);
                let v_3 = t_2.p();
                (*v_3).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                vector_u8::ctor_vector_u8_ref(&raw mut (*v_3).value, entry);
                ContainerDictionary_vector_u8::AddEntry(&raw mut (*this).manual_dict_, t_2.live());
            }
        }
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn WithDictionary(
        this: *mut Self,
        manual_dict: Span_const_vector_u16,
    ) -> *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t_1, LogMessageFatal);
                if __Cr_vector_u16_afb8d::size(entry) > Self::max_size(this) {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_1.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_65(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"At least one dictionary entry is larger than max container size.".as_ptr() as *const [i8; 65],
                    ));
                }
            }
            {
                rt::temp!(t_2, DictionaryEntry_vector_u16);
                let v_3 = t_2.p();
                (*v_3).position_hint = optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
                __Cr_vector_u16_afb8d::ctor_vector_u16_ref(&raw mut (*v_3).value, entry);
                ContainerDictionary_vector_u16::AddEntry(&raw mut (*this).manual_dict_, t_2.live());
            }
        }
        Self::Self_(this)
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_5806 {
        ContainerPrinter_5806 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_66ba {
        ContainerPrinter_66ba { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_0d2f {
        ContainerPrinter_0d2f { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_c091 {
        ContainerPrinter_c091 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_e6b8 {
        ContainerPrinter_e6b8 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_93d4 {
        ContainerPrinter_93d4 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_37a4 {
        ContainerPrinter_37a4 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_0777 {
        ContainerPrinter_0777 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_d98b {
        ContainerPrinter_d98b { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_c77d {
        ContainerPrinter_c77d { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_71f7 {
        ContainerPrinter_71f7 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_c790 {
        ContainerPrinter_c790 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_de26 {
        ContainerPrinter_de26 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_e6da {
        ContainerPrinter_e6da { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_25f2 {
        ContainerPrinter_25f2 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_f892 {
        ContainerPrinter_f892 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_b311 {
        ContainerPrinter_b311 { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> ContainerPrinter_5d9e {
        ContainerPrinter_5d9e { inner_domain: &raw const (*this).inner_ }
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut map_string_Value, this: *const Self, value: *const list_tuple_string_CopyableAny) {
        map_string_Value::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(value);
        let end_1 = list_tuple_string_CopyableAny::end_const(value);
        while op_ne___list_const_iterator_86c4_ref(begin_1, end_1) {
            let v: *const tuple_string_CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, pair_string_Value);
                map_string_Value::insert_pair_string_Value_0___map_const_iterator_7e62(
                    ret,
                    __map_const_iterator_7e62::new(map_string_Value::end(ret)),
                    {
                        AggregateOfImpl_22b7::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                )
            };
            __list_const_iterator_86c4::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut set_i32, this: *const Self, value: *const list_i32) {
        set_i32::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = list_i32::begin_const(value);
        let end_1 = list_i32::end_const(value);
        while op_ne___list_const_iterator_i32_void_ptr_ref(begin_1, end_1) {
            let v: *const i32 = begin_1.op_deref();
            set_i32::insert___tree_const_iterator_i32_50d3(
                ret,
                set_i32::end(ret),
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(&raw const (*this).inner_.base, *v),
            );
            __list_const_iterator_i32_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut string, this: *const Self, value: *const string) {
        string::__Cr_ctor_string_ref_366d5(ret, value);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut string, this: *const Self, value: *const string) {
        string::__Cr_ctor_string_ref_366d5(ret, value);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_Value_e452e, this: *const Self, value: *const list_CopyableAny) {
        *ret = __Cr_vector_Value_e452e::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, Value);
                __Cr_vector_Value_e452e::insert(
                    ret,
                    __wrap_iter_const_Value_ptr::new_Value_ptr_0(__Cr_vector_Value_e452e::end(ret)),
                    {
                        Domain_Value::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                )
            };
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_i32, this: *const Self, value: *const vector_i32) {
        vector_i32::ctor_vector_i32_ref(ret, value);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, value: *const vector_u8) {
        vector_u8::ctor_vector_u8_ref(ret, value);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, value: *const list_tuple_i8) {
        *ret = vector_u8::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_i8::begin_const(value);
        let end_1 = list_tuple_i8::end_const(value);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let v: *const tuple_i8 = begin_1.op_deref();
            vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_9acf3(
                ret,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, value: *const list_ff33) {
        *ret = vector_u8::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ff33::begin_const(value);
        let end_1 = list_ff33::end_const(value);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            let v: *const tuple_e895 = begin_1.op_deref();
            vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_9acf3(
                ret,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
                &mut MapImpl_Lambda_06ff::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, value: *const __Cr_vector_u16_afb8d) {
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(ret, value);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, value: *const list_tuple_i8) {
        *ret = __Cr_vector_u16_afb8d::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_i8::begin_const(value);
        let end_1 = list_tuple_i8::end_const(value);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let v: *const tuple_i8 = begin_1.op_deref();
            __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_77c0e(
                ret,
                __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(__Cr_vector_u16_afb8d::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, value: *const list_ff33) {
        *ret = __Cr_vector_u16_afb8d::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ff33::begin_const(value);
        let end_1 = list_ff33::end_const(value);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            let v: *const tuple_e895 = begin_1.op_deref();
            __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_77c0e(
                ret,
                __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(__Cr_vector_u16_afb8d::end(ret)),
                &mut MapImpl_Lambda_3ac6::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn GetValue(
        ret: *mut vector_DriverActionSpec,
        this: *const Self,
        value: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        *ret = vector_DriverActionSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(value);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(value);
        while op_ne___list_const_iterator_23ee_ref(begin_1, end_1) {
            let v: *const tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
            vector_DriverActionSpec::insert(
                ret,
                __wrap_iter_const_DriverActionSpec_ptr::new_DriverActionSpec_ptr_0(vector_DriverActionSpec::end(ret)),
                &mut AggregateOfImpl_DriverActionSpec_3f17::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_23ee::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn GetValue(
        ret: *mut vector_EdgeSpec,
        this: *const Self,
        value: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        *ret = vector_EdgeSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(value);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(value);
        while op_ne___list_const_iterator_d148_ref(begin_1, end_1) {
            let v: *const tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
            vector_EdgeSpec::insert(
                ret,
                __wrap_iter_const_EdgeSpec_ptr::new_EdgeSpec_ptr_0(vector_EdgeSpec::end(ret)),
                &mut AggregateOfImpl_EdgeSpec_1_4dbe::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_SourceModuleSpec, this: *const Self, value: *const list_6dd3) {
        *ret = vector_SourceModuleSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_6dd3::begin_const(value);
        let end_1 = list_6dd3::end_const(value);
        while op_ne___list_const_iterator_1e47_ref(begin_1, end_1) {
            let v: *const tuple_5bd2 = begin_1.op_deref();
            {
                rt::temp!(t_1, SourceModuleSpec);
                vector_SourceModuleSpec::insert(
                    ret,
                    __wrap_iter_const_SourceModuleSpec_ptr::new_SourceModuleSpec_ptr_0(vector_SourceModuleSpec::end(
                        ret,
                    )),
                    {
                        AggregateOfImpl_SourceModuleSpec_d111::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                )
            };
            __list_const_iterator_1e47::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_StmtSpec, this: *const Self, value: *const list_db77) {
        *ret = vector_StmtSpec::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_db77::begin_const(value);
        let end_1 = list_db77::end_const(value);
        while op_ne___list_const_iterator_c263_ref(begin_1, end_1) {
            let v: *const tuple_59c5 = begin_1.op_deref();
            vector_StmtSpec::insert(
                ret,
                __wrap_iter_const_StmtSpec_ptr::new_StmtSpec_ptr_0(vector_StmtSpec::end(ret)),
                &mut AggregateOfImpl_StmtSpec_1_041e::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_c263::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn GetValue(
        ret: *mut vector_SyntheticModuleKind,
        this: *const Self,
        value: *const list_ElementOfImplCorpusType,
    ) {
        *ret = vector_SyntheticModuleKind::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(value);
        let end_1 = list_ElementOfImplCorpusType::end_const(value);
        while op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            let v: *const ElementOfImplCorpusType = begin_1.op_deref();
            vector_SyntheticModuleKind::insert(
                ret,
                __wrap_iter_const_SyntheticModuleKind_ptr::new_SyntheticModuleKind_ptr_0(
                    vector_SyntheticModuleKind::end(ret),
                ),
                &mut ElementOfImpl_SyntheticModuleKind::GetValue(&raw const (*this).inner_, *v),
            );
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_FuzzBinopOp, this: *const Self, value: *const list_CopyableAny) {
        *ret = vector_FuzzBinopOp::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            vector_FuzzBinopOp::insert(
                ret,
                __wrap_iter_const_FuzzBinopOp_ptr::new_FuzzBinopOp_ptr_0(vector_FuzzBinopOp::end(ret)),
                &mut Domain_FuzzBinopOp::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_FieldType, this: *const Self, value: *const list_c801) {
        *ret = vector_FieldType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_c801::begin_const(value);
        let end_1 = list_c801::end_const(value);
        while op_ne___list_const_iterator_efa4_ref(begin_1, end_1) {
            let v: *const tuple_f893 = begin_1.op_deref();
            vector_FieldType::insert(
                ret,
                __wrap_iter_const_FieldType_ptr::new_FieldType_ptr_0(vector_FieldType::end(ret)),
                &mut AggregateOfImpl_FieldType_1_661c::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_efa4::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_Module, this: *const Self, value: *const list_CopyableAny) {
        *ret = vector_Module::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_CopyableAny::begin_const(value);
        let end_1 = list_CopyableAny::end_const(value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let v: *const CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, Module);
                vector_Module::insert(ret, __wrap_iter_const_Module_ptr::new_Module_ptr_0(vector_Module::end(ret)), {
                    Domain_Module::GetValue(t_1.p(), &raw const (*this).inner_, v);
                    t_1.live()
                })
            };
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_RecursionGroup, this: *const Self, value: *const list_24c3) {
        *ret = vector_RecursionGroup::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_24c3::begin_const(value);
        let end_1 = list_24c3::end_const(value);
        while op_ne___list_const_iterator_5fba_ref(begin_1, end_1) {
            let v: *const variant_37e9 = begin_1.op_deref();
            {
                rt::temp!(t_1, RecursionGroup);
                vector_RecursionGroup::insert(
                    ret,
                    __wrap_iter_const_RecursionGroup_ptr::new_RecursionGroup_ptr_0(vector_RecursionGroup::end(ret)),
                    {
                        OneOfImpl_8399::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                )
            };
            __list_const_iterator_5fba::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_SubType, this: *const Self, value: *const list_c7b7) {
        *ret = vector_SubType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_c7b7::begin_const(value);
        let end_1 = list_c7b7::end_const(value);
        while op_ne___list_const_iterator_f75f_ref(begin_1, end_1) {
            let v: *const tuple_d73d = begin_1.op_deref();
            {
                rt::temp!(t_1, SubType);
                vector_SubType::insert(
                    ret,
                    __wrap_iter_const_SubType_ptr::new_SubType_ptr_0(vector_SubType::end(ret)),
                    {
                        MapImpl_Lambda_4042::GetValue(t_1.p(), &raw const (*this).inner_, v);
                        t_1.live()
                    },
                )
            };
            __list_const_iterator_f75f::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_ValType, this: *const Self, value: *const list_98dd) {
        *ret = vector_ValType::new();
        let _result = rt::guard(ret);
        let mut begin_1 = list_98dd::begin_const(value);
        let end_1 = list_98dd::end_const(value);
        while op_ne___list_const_iterator_f3ad_ref(begin_1, end_1) {
            let v: *const tuple_8365 = begin_1.op_deref();
            vector_ValType::insert(
                ret,
                __wrap_iter_const_ValType_ptr::new_ValType_ptr_0(vector_ValType::end(ret)),
                &mut MapImpl_Lambda_5faa::GetValue(&raw const (*this).inner_, v),
            );
            __list_const_iterator_f3ad::op_inc(&raw mut begin_1);
        }
        _result.forget();
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_list_tuple_string_CopyableAny,
        this: *const Self,
        value: *const map_string_Value,
    ) {
        let mut copus_value = rt::room!(list_tuple_string_CopyableAny);
        list_tuple_string_CopyableAny::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        let mut begin_1 = map_string_Value::begin(value);
        let end_1 = map_string_Value::end_const(value);
        while op_ne___map_const_iterator_7e62_ref(begin_1, end_1) {
            {
                let elem: *const pair_const_string_Value = __map_const_iterator_7e62::op_deref(&raw const begin_1);
                let mut inner_value = rt::room!(optional_tuple_string_CopyableAny);
                {
                    rt::temp!(t_1, pair_string_Value);
                    pair_string_Value::ctor_const_string_Value_0(t_1.p(), elem);
                    AggregateOfImpl_22b7::FromValue(&raw mut inner_value, &raw const (*this).inner_, t_1.live());
                }
                let _inner_value = rt::guard(&raw mut inner_value);
                if !optional_tuple_string_CopyableAny::to_bool(&raw const inner_value) {
                    *ret = optional_list_tuple_string_CopyableAny::new(nullopt);
                    return;
                }
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(
                    &raw mut copus_value,
                    optional_tuple_string_CopyableAny::__Cr_op_deref_9f4ca(&raw mut inner_value),
                );
            }
            __map_const_iterator_7e62::op_inc(&raw mut begin_1);
        }
        optional_list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_list_i32, this: *const Self, value: *const set_i32) {
        let mut copus_value = rt::room!(list_i32);
        list_i32::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        let mut begin_1 = set_i32::begin_const(value);
        let end_1 = set_i32::end_const(value);
        while op_ne___tree_const_iterator_i32_50d3_ref(begin_1, end_1) {
            let elem: *const i32 = __tree_const_iterator_i32_50d3::op_deref(&raw const begin_1);
            let mut inner_value = DomainBase_InRangeImpl_i32_i32::FromValue(&raw const (*this).inner_.base, *elem);
            if !inner_value.__Cr_to_bool_const_7d003() {
                *ret = optional_list_i32::new_nullopt_t(nullopt);
                return;
            }
            list_i32::__Cr_push_back_i32_ref_5a43b(
                &raw mut copus_value,
                optional_i32::__Cr_op_deref_dcf9f(&raw mut inner_value),
            );
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        optional_list_i32::ctor_list_i32_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_string, this: *const Self, value: *const string) {
        optional_string::__Cr_ctor_string_ref_0_string_ref_389_8b936(ret, value);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_string, this: *const Self, value: *const string) {
        optional_string::__Cr_ctor_string_ref_0_string_ref_389_8b936(ret, value);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_list_CopyableAny,
        this: *const Self,
        value: *const __Cr_vector_Value_e452e,
    ) {
        let mut copus_value = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(__Cr_vector_Value_e452e::begin_const(value).__i_, __Cr_vector_Value_e452e::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(optional_CopyableAny);
            Domain_Value::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_CopyableAny::to_bool(&raw const inner_value) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                &raw mut copus_value,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_value),
            );
        }
        optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_vector_i32, this: *const Self, value: *const vector_i32) {
        optional_vector_i32::__Cr_ctor_vector_i32_ref_0_vector_i32_ref_389_2466f(ret, value);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_vector_u8, this: *const Self, value: *const vector_u8) {
        optional_vector_u8::__Cr_ctor_vector_u8_ref_0_vector_u8_ref_389_f8178(ret, value);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_list_tuple_i8, this: *const Self, value: *const vector_u8) {
        let mut copus_value = rt::room!(list_tuple_i8);
        list_tuple_i8::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_u8::begin_const(value).__i_, vector_u8::end_const(value).__i_) {
            let mut inner_value =
                internal_MapImpl_Lambda_InRangeImpl_i8_69b67::FromValue(&raw const (*this).inner_, elem);
            if !inner_value.to_bool() {
                *ret = optional_list_tuple_i8::new(nullopt);
                return;
            }
            list_tuple_i8::__Cr_push_back_tuple_i8_ref_eef03(
                &raw mut copus_value,
                optional_tuple_i8::__Cr_op_deref_8694e(&raw mut inner_value),
            );
        }
        optional_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_33b6, this: *const Self, value: *const vector_u8) {
        let mut copus_value = rt::room!(list_ff33);
        list_ff33::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_u8::begin_const(value).__i_, vector_u8::end_const(value).__i_) {
            let mut inner_value = MapImpl_Lambda_06ff::FromValue(&raw const (*this).inner_, elem);
            if !optional_f4fa::to_bool(&raw const inner_value) {
                *ret = optional_33b6::new(nullopt);
                return;
            }
            list_ff33::__Cr_push_back_tuple_e895_ref_37baa(
                &raw mut copus_value,
                optional_f4fa::__Cr_op_deref_eb8ad(&raw mut inner_value),
            );
        }
        optional_33b6::ctor_c507(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_vector_u16, this: *const Self, value: *const __Cr_vector_u16_afb8d) {
        optional_vector_u16::__Cr_ctor_vector_u16_ref_0_vector_u16_ref_389_0ee30(ret, value);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_list_tuple_i8, this: *const Self, value: *const __Cr_vector_u16_afb8d) {
        let mut copus_value = rt::room!(list_tuple_i8);
        list_tuple_i8::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(__Cr_vector_u16_afb8d::begin_const(value).__i_, __Cr_vector_u16_afb8d::end_const(value).__i_)
        {
            let mut inner_value =
                internal_MapImpl_Lambda_InRangeImpl_i8_ff510::FromValue(&raw const (*this).inner_, elem);
            if !inner_value.to_bool() {
                *ret = optional_list_tuple_i8::new(nullopt);
                return;
            }
            list_tuple_i8::__Cr_push_back_tuple_i8_ref_eef03(
                &raw mut copus_value,
                optional_tuple_i8::__Cr_op_deref_8694e(&raw mut inner_value),
            );
        }
        optional_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_33b6, this: *const Self, value: *const __Cr_vector_u16_afb8d) {
        let mut copus_value = rt::room!(list_ff33);
        list_ff33::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(__Cr_vector_u16_afb8d::begin_const(value).__i_, __Cr_vector_u16_afb8d::end_const(value).__i_)
        {
            let mut inner_value = MapImpl_Lambda_3ac6::FromValue(&raw const (*this).inner_, elem);
            if !optional_f4fa::to_bool(&raw const inner_value) {
                *ret = optional_33b6::new(nullopt);
                return;
            }
            list_ff33::__Cr_push_back_tuple_e895_ref_37baa(
                &raw mut copus_value,
                optional_f4fa::__Cr_op_deref_eb8ad(&raw mut inner_value),
            );
        }
        optional_33b6::ctor_c507(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_9680, this: *const Self, value: *const vector_DriverActionSpec) {
        let mut copus_value = rt::room!(list_tuple_ElementOfImplCorpusType_u8);
        list_tuple_ElementOfImplCorpusType_u8::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(vector_DriverActionSpec::begin_const(value).__i_, vector_DriverActionSpec::end_const(value).__i_)
        {
            let mut inner_value = AggregateOfImpl_DriverActionSpec_3f17::FromValue(&raw const (*this).inner_, elem);
            if !optional_tuple_ElementOfImplCorpusType_u8::to_bool(&raw const inner_value) {
                *ret = optional_9680::new_nullopt_t(nullopt);
                return;
            }
            list_tuple_ElementOfImplCorpusType_u8::__Cr_push_back_tuple_ElementOfImplCorpusType_u8_ref_e31a8(
                &raw mut copus_value,
                optional_tuple_ElementOfImplCorpusType_u8::__Cr_op_deref_8ff29(&raw mut inner_value),
            );
        }
        optional_9680::ctor_d04a(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_6b4b, this: *const Self, value: *const vector_EdgeSpec) {
        let mut copus_value = rt::room!(list_tuple_u8_ElementOfImplCorpusType);
        list_tuple_u8_ElementOfImplCorpusType::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_EdgeSpec::begin_const(value).__i_, vector_EdgeSpec::end_const(value).__i_) {
            let mut inner_value = AggregateOfImpl_EdgeSpec_1_4dbe::FromValue(&raw const (*this).inner_, elem);
            if !optional_tuple_u8_ElementOfImplCorpusType::to_bool(&raw const inner_value) {
                *ret = optional_6b4b::new_nullopt_t(nullopt);
                return;
            }
            list_tuple_u8_ElementOfImplCorpusType::__Cr_push_back_tuple_u8_ElementOfImplCorpusType_ref_92ab6(
                &raw mut copus_value,
                optional_tuple_u8_ElementOfImplCorpusType::__Cr_op_deref_f5ae8(&raw mut inner_value),
            );
        }
        optional_6b4b::ctor_c811(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_233b, this: *const Self, value: *const vector_SourceModuleSpec) {
        let mut copus_value = rt::room!(list_6dd3);
        list_6dd3::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(vector_SourceModuleSpec::begin_const(value).__i_, vector_SourceModuleSpec::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(optional_e6e0);
            AggregateOfImpl_SourceModuleSpec_d111::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_e6e0::to_bool(&raw const inner_value) {
                *ret = optional_233b::new_nullopt_t(nullopt);
                return;
            }
            list_6dd3::__Cr_push_back_tuple_5bd2_ref_8a91f(
                &raw mut copus_value,
                optional_e6e0::__Cr_op_deref_84101(&raw mut inner_value),
            );
        }
        optional_233b::ctor_24b8(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_1c55, this: *const Self, value: *const vector_StmtSpec) {
        let mut copus_value = rt::room!(list_db77);
        list_db77::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_StmtSpec::begin_const(value).__i_, vector_StmtSpec::end_const(value).__i_) {
            let mut inner_value = AggregateOfImpl_StmtSpec_1_041e::FromValue(&raw const (*this).inner_, elem);
            if !optional_68f1::to_bool(&raw const inner_value) {
                *ret = optional_1c55::new_nullopt_t(nullopt);
                return;
            }
            list_db77::__Cr_push_back_tuple_59c5_ref_523da(
                &raw mut copus_value,
                optional_68f1::__Cr_op_deref_d9b8b(&raw mut inner_value),
            );
        }
        optional_1c55::ctor_7eb3(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_list_ElementOfImplCorpusType,
        this: *const Self,
        value: *const vector_SyntheticModuleKind,
    ) {
        let mut copus_value = rt::room!(list_ElementOfImplCorpusType);
        list_ElementOfImplCorpusType::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(
            vector_SyntheticModuleKind::begin_const(value).__i_,
            vector_SyntheticModuleKind::end_const(value).__i_,
        ) {
            let mut inner_value = ElementOfImpl_SyntheticModuleKind::FromValue(&raw const (*this).inner_, *elem);
            if !inner_value.to_bool() {
                *ret = optional_list_ElementOfImplCorpusType::new_nullopt_t(nullopt);
                return;
            }
            list_ElementOfImplCorpusType::__Cr_push_back_ElementOfImplCorpusType_ref_12e5c(
                &raw mut copus_value,
                optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_value),
            );
        }
        optional_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_list_CopyableAny, this: *const Self, value: *const vector_FuzzBinopOp) {
        let mut copus_value = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_FuzzBinopOp::begin_const(value).__i_, vector_FuzzBinopOp::end_const(value).__i_) {
            let mut inner_value = rt::room!(optional_CopyableAny);
            Domain_FuzzBinopOp::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_CopyableAny::to_bool(&raw const inner_value) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                &raw mut copus_value,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_value),
            );
        }
        optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_18f4, this: *const Self, value: *const vector_FieldType) {
        let mut copus_value = rt::room!(list_c801);
        list_c801::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_FieldType::begin_const(value).__i_, vector_FieldType::end_const(value).__i_) {
            let mut inner_value = AggregateOfImpl_FieldType_1_661c::FromValue(&raw const (*this).inner_, elem);
            if !optional_726f::to_bool(&raw const inner_value) {
                *ret = optional_18f4::new_nullopt_t(nullopt);
                return;
            }
            list_c801::__Cr_push_back_tuple_f893_ref_3273e(
                &raw mut copus_value,
                optional_726f::__Cr_op_deref_7f5b2(&raw mut inner_value),
            );
        }
        optional_18f4::ctor_f2db(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_list_CopyableAny, this: *const Self, value: *const vector_Module) {
        let mut copus_value = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_Module::begin_const(value).__i_, vector_Module::end_const(value).__i_) {
            let mut inner_value = rt::room!(optional_CopyableAny);
            Domain_Module::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_CopyableAny::to_bool(&raw const inner_value) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            list_CopyableAny::__Cr_push_back_CopyableAny_ref_2204a(
                &raw mut copus_value,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut inner_value),
            );
        }
        optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_b3f1, this: *const Self, value: *const vector_RecursionGroup) {
        let mut copus_value = rt::room!(list_24c3);
        list_24c3::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in
            rt::each(vector_RecursionGroup::begin_const(value).__i_, vector_RecursionGroup::end_const(value).__i_)
        {
            let mut inner_value = rt::room!(optional_2e7d);
            OneOfImpl_8399::FromValue(&raw mut inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_2e7d::to_bool(&raw const inner_value) {
                *ret = optional_b3f1::new_nullopt_t(nullopt);
                return;
            }
            list_24c3::__Cr_push_back_variant_37e9_ref_42c35(
                &raw mut copus_value,
                optional_2e7d::__Cr_op_deref_709e5(&raw mut inner_value),
            );
        }
        optional_b3f1::ctor_3f38(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_91ca, this: *const Self, value: *const vector_SubType) {
        let mut copus_value = rt::room!(list_c7b7);
        list_c7b7::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_SubType::begin_const(value).__i_, vector_SubType::end_const(value).__i_) {
            rt::large!(inner_value, optional_2562);
            MapImpl_Lambda_4042::FromValue(inner_value, &raw const (*this).inner_, elem);
            let _inner_value = rt::guard(inner_value);
            if !optional_2562::to_bool(inner_value) {
                *ret = optional_91ca::new_nullopt_t(nullopt);
                return;
            }
            list_c7b7::__Cr_push_back_tuple_d73d_ref_b6a3e(
                &raw mut copus_value,
                optional_2562::__Cr_op_deref_7dbbb(inner_value),
            );
        }
        optional_91ca::ctor_4e65(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_7ca1, this: *const Self, value: *const vector_ValType) {
        let mut copus_value = rt::room!(list_98dd);
        list_98dd::ctor(&raw mut copus_value);
        let _copus_value = rt::guard(&raw mut copus_value);
        for elem in rt::each(vector_ValType::begin_const(value).__i_, vector_ValType::end_const(value).__i_) {
            let mut inner_value = MapImpl_Lambda_5faa::FromValue(&raw const (*this).inner_, elem);
            if !optional_a48c::to_bool(&raw const inner_value) {
                *ret = optional_7ca1::new_nullopt_t(nullopt);
                return;
            }
            list_98dd::__Cr_push_back_tuple_8365_ref_ea212(
                &raw mut copus_value,
                optional_a48c::__Cr_op_deref_e07d4(&raw mut inner_value),
            );
        }
        optional_7ca1::ctor_a6f1(ret, &raw mut copus_value);
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut optional_list_tuple_string_CopyableAny,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_tuple_string_CopyableAny::new(nullopt);
                return;
            }
            let mut res = rt::room!(list_tuple_string_CopyableAny);
            list_tuple_string_CopyableAny::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_tuple_string_CopyableAny);
                    AggregateOfImpl_22b7::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_tuple_string_CopyableAny::to_bool(&raw const parsed_elem) {
                        list_tuple_string_CopyableAny::insert(
                            &raw mut res,
                            __list_const_iterator_86c4::new(list_tuple_string_CopyableAny::end(&raw mut res)),
                            optional_tuple_string_CopyableAny::__Cr_op_deref_f6fef(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_list_tuple_string_CopyableAny::new(nullopt);
                        return;
                    }
                }
            }
            optional_list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_i32, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_i32::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_i32);
            list_i32::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = DomainBase_InRangeImpl_i32_i32::ParseCorpus(&raw const (*this).inner_.base, elem);
                if parsed_elem.__Cr_to_bool_const_7d003() {
                    list_i32::insert(
                        &raw mut res,
                        __list_const_iterator_i32_void_ptr::new(list_i32::end(&raw mut res)),
                        optional_i32::__Cr_op_deref_ddeea(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_list_i32::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_list_i32::ctor_list_i32_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_string, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_string(ret, obj);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_string, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_string(ret, obj);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_CopyableAny, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_CopyableAny);
            list_CopyableAny::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_CopyableAny);
                    Domain_Value::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_CopyableAny::to_bool(&raw const parsed_elem) {
                        list_CopyableAny::insert(
                            &raw mut res,
                            __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut res)),
                            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_vector_i32, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_i32(ret, obj);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_vector_u8, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_u8(ret, obj);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_tuple_i8, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_tuple_i8::new(nullopt);
                return;
            }
            let mut res = rt::room!(list_tuple_i8);
            list_tuple_i8::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    internal_MapImpl_Lambda_InRangeImpl_i8_69b67::ParseCorpus(&raw const (*this).inner_, elem);
                if parsed_elem.to_bool() {
                    list_tuple_i8::insert(
                        &raw mut res,
                        __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(&raw mut res)),
                        optional_tuple_i8::__Cr_op_deref_519e0(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_list_tuple_i8::new(nullopt);
                    return;
                }
            }
            optional_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_33b6, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_33b6::new(nullopt);
                return;
            }
            let mut res = rt::room!(list_ff33);
            list_ff33::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = MapImpl_Lambda_06ff::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_f4fa::to_bool(&raw const parsed_elem) {
                    list_ff33::insert(
                        &raw mut res,
                        __list_const_iterator_c0c8::new(list_ff33::end(&raw mut res)),
                        optional_f4fa::__Cr_op_deref_2213f(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_33b6::new(nullopt);
                    return;
                }
            }
            optional_33b6::ctor_c507(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_vector_u16, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        IRObject::ToCorpus_vector_u16(ret, obj);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_tuple_i8, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_tuple_i8::new(nullopt);
                return;
            }
            let mut res = rt::room!(list_tuple_i8);
            list_tuple_i8::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    internal_MapImpl_Lambda_InRangeImpl_i8_ff510::ParseCorpus(&raw const (*this).inner_, elem);
                if parsed_elem.to_bool() {
                    list_tuple_i8::insert(
                        &raw mut res,
                        __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(&raw mut res)),
                        optional_tuple_i8::__Cr_op_deref_519e0(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_list_tuple_i8::new(nullopt);
                    return;
                }
            }
            optional_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_33b6, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_33b6::new(nullopt);
                return;
            }
            let mut res = rt::room!(list_ff33);
            list_ff33::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = MapImpl_Lambda_3ac6::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_f4fa::to_bool(&raw const parsed_elem) {
                    list_ff33::insert(
                        &raw mut res,
                        __list_const_iterator_c0c8::new(list_ff33::end(&raw mut res)),
                        optional_f4fa::__Cr_op_deref_2213f(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_33b6::new(nullopt);
                    return;
                }
            }
            optional_33b6::ctor_c507(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_9680, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_9680::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_tuple_ElementOfImplCorpusType_u8);
            list_tuple_ElementOfImplCorpusType_u8::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem =
                    AggregateOfImpl_DriverActionSpec_3f17::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_tuple_ElementOfImplCorpusType_u8::to_bool(&raw const parsed_elem) {
                    list_tuple_ElementOfImplCorpusType_u8::insert(
                        &raw mut res,
                        __list_const_iterator_23ee::new(list_tuple_ElementOfImplCorpusType_u8::end(&raw mut res)),
                        optional_tuple_ElementOfImplCorpusType_u8::__Cr_op_deref_b297f(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_9680::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_9680::ctor_d04a(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_6b4b, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_6b4b::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_tuple_u8_ElementOfImplCorpusType);
            list_tuple_u8_ElementOfImplCorpusType::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_EdgeSpec_1_4dbe::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_tuple_u8_ElementOfImplCorpusType::to_bool(&raw const parsed_elem) {
                    list_tuple_u8_ElementOfImplCorpusType::insert(
                        &raw mut res,
                        __list_const_iterator_d148::new(list_tuple_u8_ElementOfImplCorpusType::end(&raw mut res)),
                        optional_tuple_u8_ElementOfImplCorpusType::__Cr_op_deref_fc100(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_6b4b::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_6b4b::ctor_c811(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_233b, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_233b::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_6dd3);
            list_6dd3::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_e6e0);
                    AggregateOfImpl_SourceModuleSpec_d111::ParseCorpus(
                        &raw mut parsed_elem,
                        &raw const (*this).inner_,
                        elem,
                    );
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_e6e0::to_bool(&raw const parsed_elem) {
                        list_6dd3::insert(
                            &raw mut res,
                            __list_const_iterator_1e47::new(list_6dd3::end(&raw mut res)),
                            optional_e6e0::__Cr_op_deref_24a4d(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_233b::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_233b::ctor_24b8(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_1c55, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_1c55::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_db77);
            list_db77::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_StmtSpec_1_041e::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_68f1::to_bool(&raw const parsed_elem) {
                    list_db77::insert(
                        &raw mut res,
                        __list_const_iterator_c263::new(list_db77::end(&raw mut res)),
                        optional_68f1::__Cr_op_deref_4b6e7(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_1c55::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_1c55::ctor_7eb3(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut optional_list_ElementOfImplCorpusType,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_ElementOfImplCorpusType::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_ElementOfImplCorpusType);
            list_ElementOfImplCorpusType::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = ElementOfImpl_SyntheticModuleKind::ParseCorpus(&raw const (*this).inner_, elem);
                if parsed_elem.to_bool() {
                    list_ElementOfImplCorpusType::insert(
                        &raw mut res,
                        __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(list_ElementOfImplCorpusType::end(
                            &raw mut res,
                        )),
                        optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_list_ElementOfImplCorpusType::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_CopyableAny, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_CopyableAny);
            list_CopyableAny::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_CopyableAny);
                    Domain_FuzzBinopOp::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_CopyableAny::to_bool(&raw const parsed_elem) {
                        list_CopyableAny::insert(
                            &raw mut res,
                            __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut res)),
                            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_18f4, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_18f4::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_c801);
            list_c801::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = AggregateOfImpl_FieldType_1_661c::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_726f::to_bool(&raw const parsed_elem) {
                    list_c801::insert(
                        &raw mut res,
                        __list_const_iterator_efa4::new(list_c801::end(&raw mut res)),
                        optional_726f::__Cr_op_deref_1ca22(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_18f4::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_18f4::ctor_f2db(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_list_CopyableAny, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_CopyableAny);
            list_CopyableAny::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_CopyableAny);
                    Domain_Module::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_CopyableAny::to_bool(&raw const parsed_elem) {
                        list_CopyableAny::insert(
                            &raw mut res,
                            __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut res)),
                            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_list_CopyableAny::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_b3f1, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_b3f1::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_24c3);
            list_24c3::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    let mut parsed_elem = rt::room!(optional_2e7d);
                    OneOfImpl_8399::ParseCorpus(&raw mut parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(&raw mut parsed_elem);
                    if optional_2e7d::to_bool(&raw const parsed_elem) {
                        list_24c3::insert(
                            &raw mut res,
                            __list_const_iterator_5fba::new(list_24c3::end(&raw mut res)),
                            optional_2e7d::__Cr_op_deref_44aac(&raw mut parsed_elem),
                        );
                    } else {
                        *ret = optional_b3f1::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_b3f1::ctor_3f38(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_91ca, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_91ca::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_c7b7);
            list_c7b7::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                {
                    rt::large!(parsed_elem, optional_2562);
                    MapImpl_Lambda_4042::ParseCorpus(parsed_elem, &raw const (*this).inner_, elem);
                    let _parsed_elem = rt::guard(parsed_elem);
                    if optional_2562::to_bool(parsed_elem) {
                        list_c7b7::insert(
                            &raw mut res,
                            __list_const_iterator_f75f::new(list_c7b7::end(&raw mut res)),
                            optional_2562::__Cr_op_deref_43b43(parsed_elem),
                        );
                    } else {
                        *ret = optional_91ca::new_nullopt_t(nullopt);
                        return;
                    }
                }
            }
            optional_91ca::ctor_4e65(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_7ca1, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        {
            let mut subs = IRObject::Subs(obj);
            if !optional_Span_const_IRObject::to_bool(&raw const subs) {
                *ret = optional_7ca1::new_nullopt_t(nullopt);
                return;
            }
            let mut res = rt::room!(list_98dd);
            list_98dd::ctor(&raw mut res);
            let _res = rt::guard(&raw mut res);
            let range_1: *mut Span_const_IRObject = optional_Span_const_IRObject::op_deref(&raw mut subs);
            for elem in rt::each((*range_1).begin(), (*range_1).end()) {
                let mut parsed_elem = MapImpl_Lambda_5faa::ParseCorpus(&raw const (*this).inner_, elem);
                if optional_a48c::to_bool(&raw const parsed_elem) {
                    list_98dd::insert(
                        &raw mut res,
                        __list_const_iterator_f3ad::new(list_98dd::end(&raw mut res)),
                        optional_a48c::__Cr_op_deref_08d2a(&raw mut parsed_elem),
                    );
                } else {
                    *ret = optional_7ca1::new_nullopt_t(nullopt);
                    return;
                }
            }
            optional_7ca1::ctor_a6f1(ret, &raw mut res);
        }
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_tuple_string_CopyableAny) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(v);
        let end_1 = list_tuple_string_CopyableAny::end_const(v);
        while op_ne___list_const_iterator_86c4_ref(begin_1, end_1) {
            let elem: *const tuple_string_CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_22b7::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_86c4::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_i32) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_i32::begin_const(v);
        let end_1 = list_i32::end_const(v);
        while op_ne___list_const_iterator_i32_void_ptr_ref(begin_1, end_1) {
            let elem: *const i32 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(t_1.p(), &raw const (*this).inner_.base, *elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_i32_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const string) {
        IRObject::FromCorpus_string(ret, v);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const string) {
        IRObject::FromCorpus_string(ret, v);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_CopyableAny) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let elem: *const CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain_Value::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const vector_i32) {
        IRObject::FromCorpus_vector_i32(ret, v);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const vector_u8) {
        IRObject::FromCorpus_vector_u8(ret, v);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_tuple_i8) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_i8::begin_const(v);
        let end_1 = list_tuple_i8::end_const(v);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let elem: *const tuple_i8 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                internal_MapImpl_Lambda_InRangeImpl_i8_69b67::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_ff33) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_ff33::begin_const(v);
        let end_1 = list_ff33::end_const(v);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            let elem: *const tuple_e895 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_06ff::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const __Cr_vector_u16_afb8d) {
        IRObject::FromCorpus_vector_u16(ret, v);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_tuple_i8) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_i8::begin_const(v);
        let end_1 = list_tuple_i8::end_const(v);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let elem: *const tuple_i8 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                internal_MapImpl_Lambda_InRangeImpl_i8_ff510::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_ff33) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_ff33::begin_const(v);
        let end_1 = list_ff33::end_const(v);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            let elem: *const tuple_e895 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_3ac6::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(v);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(v);
        while op_ne___list_const_iterator_23ee_ref(begin_1, end_1) {
            let elem: *const tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_DriverActionSpec_3f17::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_23ee::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(v);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(v);
        while op_ne___list_const_iterator_d148_ref(begin_1, end_1) {
            let elem: *const tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_EdgeSpec_1_4dbe::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_6dd3) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_6dd3::begin_const(v);
        let end_1 = list_6dd3::end_const(v);
        while op_ne___list_const_iterator_1e47_ref(begin_1, end_1) {
            let elem: *const tuple_5bd2 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_SourceModuleSpec_d111::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_1e47::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_db77) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_db77::begin_const(v);
        let end_1 = list_db77::end_const(v);
        while op_ne___list_const_iterator_c263_ref(begin_1, end_1) {
            let elem: *const tuple_59c5 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_StmtSpec_1_041e::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_c263::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_ElementOfImplCorpusType) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(v);
        let end_1 = list_ElementOfImplCorpusType::end_const(v);
        while op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            let elem: *const ElementOfImplCorpusType = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                ElementOfImpl_SyntheticModuleKind::SerializeCorpus(t_1.p(), &raw const (*this).inner_, *elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_CopyableAny) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let elem: *const CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain_FuzzBinopOp::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_c801) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_c801::begin_const(v);
        let end_1 = list_c801::end_const(v);
        while op_ne___list_const_iterator_efa4_ref(begin_1, end_1) {
            let elem: *const tuple_f893 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                AggregateOfImpl_FieldType_1_661c::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_efa4::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_CopyableAny) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_CopyableAny::begin_const(v);
        let end_1 = list_CopyableAny::end_const(v);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let elem: *const CopyableAny = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                Domain_Module::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_24c3) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_24c3::begin_const(v);
        let end_1 = list_24c3::end_const(v);
        while op_ne___list_const_iterator_5fba_ref(begin_1, end_1) {
            let elem: *const variant_37e9 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                OneOfImpl_8399::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_5fba::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_c7b7) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_c7b7::begin_const(v);
        let end_1 = list_c7b7::end_const(v);
        while op_ne___list_const_iterator_f75f_ref(begin_1, end_1) {
            let elem: *const tuple_d73d = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_4042::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_f75f::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const list_98dd) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs: *mut vector_IRObject = IRObject::MutableSubs(ret);
        let mut begin_1 = list_98dd::begin_const(v);
        let end_1 = list_98dd::end_const(v);
        while op_ne___list_const_iterator_f3ad_ref(begin_1, end_1) {
            let elem: *const tuple_8365 = begin_1.op_deref();
            {
                rt::temp!(t_1, IRObject);
                MapImpl_Lambda_5faa::SerializeCorpus(t_1.p(), &raw const (*this).inner_, elem);
                vector_IRObject::push_back(subs, t_1.live());
            }
            __list_const_iterator_f3ad::op_inc(&raw mut begin_1);
        }
        _obj.forget();
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_string_CopyableAny,
    ) {
        // Check size.
        if list_tuple_string_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_string_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_tuple_string_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_string_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_string_CopyableAny::begin_const(corpus_value);
        let end_1 = list_tuple_string_CopyableAny::end_const(corpus_value);
        while op_ne___list_const_iterator_86c4_ref(begin_1, end_1) {
            {
                let elem: *const tuple_string_CopyableAny = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_22b7::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_86c4::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_i32) {
        // Check size.
        if list_i32::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_i32::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_i32::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_i32::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_i32::begin_const(corpus_value);
        let end_1 = list_i32::end_const(corpus_value);
        while op_ne___list_const_iterator_i32_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const i32 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                InRangeImpl_i32::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_i32_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const string) {
        // Check size.
        if string::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, string::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && string::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, string::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(string::begin_const(corpus_value).__i_, string::end_const(corpus_value).__i_) {
            let mut s = rt::room!(Status);
            ArbitraryImpl_i8::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const string) {
        // Check size.
        if string::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, string::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && string::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, string::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(string::begin_const(corpus_value).__i_, string::end_const(corpus_value).__i_) {
            let mut s = rt::room!(Status);
            InRangeImpl_i8::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_CopyableAny) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const CopyableAny = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain_Value::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const vector_i32) {
        // Check size.
        if vector_i32::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, vector_i32::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && vector_i32::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, vector_i32::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(vector_i32::begin_const(corpus_value).__i_, vector_i32::end_const(corpus_value).__i_) {
            let mut s = rt::room!(Status);
            InRangeImpl_i32::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const vector_u8) {
        // Check size.
        if vector_u8::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, vector_u8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && vector_u8::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, vector_u8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(vector_u8::begin_const(corpus_value).__i_, vector_u8::end_const(corpus_value).__i_) {
            let mut s = rt::room!(Status);
            ArbitraryImpl_u8::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_tuple_i8) {
        // Check size.
        if list_tuple_i8::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_i8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_tuple_i8::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_i8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_i8::begin_const(corpus_value);
        let end_1 = list_tuple_i8::end_const(corpus_value);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const tuple_i8 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                internal_MapImpl_Lambda_InRangeImpl_i8_69b67::ValidateCorpusValue(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_ff33) {
        // Check size.
        if list_ff33::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_ff33::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_ff33::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_ff33::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_ff33::begin_const(corpus_value);
        let end_1 = list_ff33::end_const(corpus_value);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            {
                let elem: *const tuple_e895 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_06ff::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const __Cr_vector_u16_afb8d) {
        // Check size.
        if __Cr_vector_u16_afb8d::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, __Cr_vector_u16_afb8d::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && __Cr_vector_u16_afb8d::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, __Cr_vector_u16_afb8d::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(
            __Cr_vector_u16_afb8d::begin_const(corpus_value).__i_,
            __Cr_vector_u16_afb8d::end_const(corpus_value).__i_,
        ) {
            let mut s = rt::room!(Status);
            ArbitraryImpl_u16::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    StrCat(
                        t_11.p(),
                        {
                            t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_13
                        },
                        {
                            AlphaNum::ctor(t_12, i);
                            t_12
                        },
                    );
                    Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_tuple_i8) {
        // Check size.
        if list_tuple_i8::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_i8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_tuple_i8::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_i8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_i8::begin_const(corpus_value);
        let end_1 = list_tuple_i8::end_const(corpus_value);
        while op_ne___list_const_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const tuple_i8 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                internal_MapImpl_Lambda_InRangeImpl_i8_ff510::ValidateCorpusValue(
                    &raw mut s,
                    &raw const (*this).inner_,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_ff33) {
        // Check size.
        if list_ff33::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_ff33::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_ff33::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_ff33::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_ff33::begin_const(corpus_value);
        let end_1 = list_ff33::end_const(corpus_value);
        while op_ne___list_const_iterator_c0c8_ref(begin_1, end_1) {
            {
                let elem: *const tuple_e895 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_3ac6::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_c0c8::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        // Check size.
        if list_tuple_ElementOfImplCorpusType_u8::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_ElementOfImplCorpusType_u8::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && list_tuple_ElementOfImplCorpusType_u8::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_ElementOfImplCorpusType_u8::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin_const(corpus_value);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end_const(corpus_value);
        while op_ne___list_const_iterator_23ee_ref(begin_1, end_1) {
            {
                let elem: *const tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_DriverActionSpec_3f17::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_23ee::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        // Check size.
        if list_tuple_u8_ElementOfImplCorpusType::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_tuple_u8_ElementOfImplCorpusType::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && list_tuple_u8_ElementOfImplCorpusType::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_tuple_u8_ElementOfImplCorpusType::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin_const(corpus_value);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end_const(corpus_value);
        while op_ne___list_const_iterator_d148_ref(begin_1, end_1) {
            {
                let elem: *const tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_EdgeSpec_1_4dbe::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_d148::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_6dd3) {
        // Check size.
        if list_6dd3::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_6dd3::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_6dd3::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_6dd3::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_6dd3::begin_const(corpus_value);
        let end_1 = list_6dd3::end_const(corpus_value);
        while op_ne___list_const_iterator_1e47_ref(begin_1, end_1) {
            {
                let elem: *const tuple_5bd2 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_SourceModuleSpec_d111::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_1e47::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_db77) {
        // Check size.
        if list_db77::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_db77::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_db77::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_db77::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_db77::begin_const(corpus_value);
        let end_1 = list_db77::end_const(corpus_value);
        while op_ne___list_const_iterator_c263_ref(begin_1, end_1) {
            {
                let elem: *const tuple_59c5 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_StmtSpec_1_041e::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_c263::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list_ElementOfImplCorpusType,
    ) {
        // Check size.
        if list_ElementOfImplCorpusType::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_ElementOfImplCorpusType::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_ElementOfImplCorpusType::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_ElementOfImplCorpusType::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_ElementOfImplCorpusType::begin_const(corpus_value);
        let end_1 = list_ElementOfImplCorpusType::end_const(corpus_value);
        while op_ne___list_const_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const ElementOfImplCorpusType = begin_1.op_deref();
                let mut s = rt::room!(Status);
                ElementOfImpl_SyntheticModuleKind::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, *elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_CopyableAny) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const CopyableAny = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain_FuzzBinopOp::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_c801) {
        // Check size.
        if list_c801::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_c801::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_c801::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_c801::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_c801::begin_const(corpus_value);
        let end_1 = list_c801::end_const(corpus_value);
        while op_ne___list_const_iterator_efa4_ref(begin_1, end_1) {
            {
                let elem: *const tuple_f893 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                AggregateOfImpl_FieldType_1_661c::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_efa4::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_CopyableAny) {
        // Check size.
        if list_CopyableAny::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_CopyableAny::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_CopyableAny::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_CopyableAny::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_CopyableAny::begin_const(corpus_value);
        let end_1 = list_CopyableAny::end_const(corpus_value);
        while op_ne___list_const_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            {
                let elem: *const CopyableAny = begin_1.op_deref();
                let mut s = rt::room!(Status);
                Domain_Module::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_24c3) {
        // Check size.
        if list_24c3::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_24c3::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_24c3::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_24c3::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_24c3::begin_const(corpus_value);
        let end_1 = list_24c3::end_const(corpus_value);
        while op_ne___list_const_iterator_5fba_ref(begin_1, end_1) {
            {
                let elem: *const variant_37e9 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                OneOfImpl_8399::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_5fba::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_c7b7) {
        // Check size.
        if list_c7b7::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_c7b7::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_c7b7::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_c7b7::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_c7b7::begin_const(corpus_value);
        let end_1 = list_c7b7::end_const(corpus_value);
        while op_ne___list_const_iterator_f75f_ref(begin_1, end_1) {
            {
                let elem: *const tuple_d73d = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_4042::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_f75f::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const list_98dd) {
        // Check size.
        if list_98dd::size(corpus_value) < Self::min_size(this) {
            {
                rt::large!(t_2, AlphaNum);
                rt::large!(t_3, AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                let mut t_5 = rt::room!(AlphaNum);
                rt::temp!(t_1, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_1.p(),
                    {
                        t_4 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::ctor_usize(t_2, list_98dd::size(corpus_value));
                        t_2
                    },
                    {
                        t_5 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_5
                    },
                    {
                        AlphaNum::ctor_usize(t_3, Self::min_size(this));
                        t_3
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_1.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && list_98dd::size(corpus_value) > Self::max_size(this) {
            {
                rt::large!(t_7, AlphaNum);
                rt::large!(t_8, AlphaNum);
                let mut t_9 = rt::room!(AlphaNum);
                let mut t_10 = rt::room!(AlphaNum);
                rt::temp!(t_6, string);
                StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                    t_6.p(),
                    {
                        t_9 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_9
                    },
                    {
                        AlphaNum::ctor_usize(t_7, list_98dd::size(corpus_value));
                        t_7
                    },
                    {
                        t_10 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_10
                    },
                    {
                        AlphaNum::ctor_usize(t_8, Self::max_size(this));
                        t_8
                    },
                );
                InvalidArgumentError_string_void(
                    ret,
                    t_6.live(),
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin_1 = list_98dd::begin_const(corpus_value);
        let end_1 = list_98dd::end_const(corpus_value);
        while op_ne___list_const_iterator_f3ad_ref(begin_1, end_1) {
            {
                let elem: *const tuple_8365 = begin_1.op_deref();
                let mut s = rt::room!(Status);
                MapImpl_Lambda_5faa::ValidateCorpusValue(&raw mut s, &raw const (*this).inner_, elem);
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::large!(t_12, AlphaNum);
                        let mut t_13 = rt::room!(AlphaNum);
                        rt::temp!(t_11, string);
                        StrCat(
                            t_11.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_13
                            },
                            {
                                AlphaNum::ctor(t_12, i);
                                t_12
                            },
                        );
                        Prefix(ret, &raw const s, string::to_string_view(t_11.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator_f3ad::op_inc(&raw mut begin_1);
        }
        OkStatus(ret);
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn ChooseRandomInitialSize(this: *mut Self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size_ = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size_ }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional_usize::value_or_usize_ref_const(
            &raw const (*this).max_size_,
            max_usize(&raw const (*this).min_size_, kDefaultContainerMaxSize_.p()),
        )
    }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size_ }
}

impl ContainerOfImplBase_7ef9 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut AssociativeContainerOfImpl_map_string_Value_0029 {
        this as *mut AssociativeContainerOfImpl_map_string_Value_0029
    }
}

impl ContainerOfImplBase_9389 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
        this as *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8 {
        this as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_string_InRangeImpl_i8 {
        this as *mut SequenceContainerOfImpl_string_InRangeImpl_i8
    }
}

impl ContainerOfImplBase_69ee {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_Value_Domain_Value {
        this as *mut SequenceContainerOfImpl_vector_Value_Domain_Value
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
        this as *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
        this as *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8
    }
}

impl ContainerOfImplBase_d4a7 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u8_7bbb {
        this as *mut SequenceContainerOfImpl_vector_u8_7bbb
    }
}

impl ContainerOfImplBase_128c {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u8_8317 {
        this as *mut SequenceContainerOfImpl_vector_u8_8317
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
        this as *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16
    }
}

impl ContainerOfImplBase_4c38 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u16_fd77 {
        this as *mut SequenceContainerOfImpl_vector_u16_fd77
    }
}

impl ContainerOfImplBase_0466 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_u16_fa3a {
        this as *mut SequenceContainerOfImpl_vector_u16_fa3a
    }
}

impl ContainerOfImplBase_2a4c {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_cccd {
        this as *mut SequenceContainerOfImpl_cccd
    }
}

impl ContainerOfImplBase_89a0 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
        this as *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25
    }
}

impl ContainerOfImplBase_db18 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_4edc {
        this as *mut SequenceContainerOfImpl_4edc
    }
}

impl ContainerOfImplBase_72c1 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_StmtSpec_3667 {
        this as *mut SequenceContainerOfImpl_vector_StmtSpec_3667
    }
}

impl ContainerOfImplBase_eb73 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_0fef {
        this as *mut SequenceContainerOfImpl_0fef
    }
}

impl ContainerOfImplBase_d0f4 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_a678 {
        this as *mut SequenceContainerOfImpl_a678
    }
}

impl ContainerOfImplBase_806d {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_FieldType_ad7d {
        this as *mut SequenceContainerOfImpl_vector_FieldType_ad7d
    }
}

impl ContainerOfImplBase_4c63 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_Module_Domain_Module {
        this as *mut SequenceContainerOfImpl_vector_Module_Domain_Module
    }
}

impl ContainerOfImplBase_7eda {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_6df2 {
        this as *mut SequenceContainerOfImpl_6df2
    }
}

impl ContainerOfImplBase_3ae1 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_SubType_db79 {
        this as *mut SequenceContainerOfImpl_vector_SubType_db79
    }
}

impl ContainerOfImplBase_3040 {
    #[inline]
    pub unsafe fn Self_(this: *mut Self) -> *mut SequenceContainerOfImpl_vector_ValType_dc8a {
        this as *mut SequenceContainerOfImpl_vector_ValType_dc8a
    }
}

impl ContainerOfImplBase_80f1 {
    #[inline]
    pub unsafe fn GetManualDict(this: *mut Self) -> *mut ContainerDictionary_string {
        if __Cr___optional_storage_base_function_fn_3a3a3::has_value(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !op_eq_vector_string(
            __Cr_optional_function_fn_77e64::op_deref(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_string);
            __Cr_function_fn_53e4b::call(
                &raw mut manual_dict,
                __Cr_optional_function_fn_77e64::op_deref(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span_const_string::new_string_ptr(
                    vector_string::data(&raw mut manual_dict),
                    vector_string::__Cr_size_const_b1cb9(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_77e64::op_assign(&raw mut (*this).manual_dict_provider_, nullopt);
        }
        &raw mut (*this).manual_dict_
    }
}

impl ContainerOfImplBase_1892 {
    #[inline]
    pub unsafe fn GetManualDict(this: *mut Self) -> *mut ContainerDictionary_string {
        if __Cr___optional_storage_base_function_fn_3a3a3::has_value(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !op_eq_vector_string(
            __Cr_optional_function_fn_77e64::op_deref(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_string);
            __Cr_function_fn_53e4b::call(
                &raw mut manual_dict,
                __Cr_optional_function_fn_77e64::op_deref(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span_const_string::new_string_ptr(
                    vector_string::data(&raw mut manual_dict),
                    vector_string::__Cr_size_const_b1cb9(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_77e64::op_assign(&raw mut (*this).manual_dict_provider_, nullopt);
        }
        &raw mut (*this).manual_dict_
    }
}

impl ContainerOfImplBase_1da4 {
    #[inline]
    pub unsafe fn GetManualDict(this: *mut Self) -> *mut ContainerDictionary_vector_i32 {
        if __Cr___optional_storage_base_function_fn_f2428::has_value(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !op_eq_vector_vector_i32(
            __Cr_optional_function_fn_ecb0b::op_deref(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_i32);
            __Cr_function_fn_d075e::call(
                &raw mut manual_dict,
                __Cr_optional_function_fn_ecb0b::op_deref(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span_const_vector_i32::new(
                    vector_vector_i32::data(&raw mut manual_dict),
                    vector_vector_i32::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_ecb0b::op_assign(&raw mut (*this).manual_dict_provider_, nullopt);
        }
        &raw mut (*this).manual_dict_
    }
}

impl ContainerOfImplBase_911b {
    #[inline]
    pub unsafe fn GetManualDict(this: *mut Self) -> *mut ContainerDictionary_vector_u8 {
        if __Cr___optional_storage_base_function_fn_ffc03::has_value(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !op_eq_vector_vector_u8(
            __Cr_optional_function_fn_ec40c::op_deref(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_u8);
            __Cr_function_fn_44151::call(
                &raw mut manual_dict,
                __Cr_optional_function_fn_ec40c::op_deref(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span_const_vector_u8::new(
                    vector_vector_u8::data(&raw mut manual_dict),
                    vector_vector_u8::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_ec40c::op_assign(&raw mut (*this).manual_dict_provider_, nullopt);
        }
        &raw mut (*this).manual_dict_
    }
}

impl ContainerOfImplBase_c3e7 {
    #[inline]
    pub unsafe fn GetManualDict(this: *mut Self) -> *mut ContainerDictionary_vector_u16 {
        if __Cr___optional_storage_base_function_fn_eb569::has_value(
            &raw const (*this).manual_dict_provider_.base.base.base.base.base,
        ) && !op_eq_vector_vector_u16(
            __Cr_optional_function_fn_75944::op_deref(&raw mut (*this).manual_dict_provider_),
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let mut manual_dict = rt::room!(vector_vector_u16);
            __Cr_function_fn_2293d::call(
                &raw mut manual_dict,
                __Cr_optional_function_fn_75944::op_deref(&raw mut (*this).manual_dict_provider_),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::WithDictionary(
                this,
                Span_const_vector_u16::new(
                    vector_vector_u16::data(&raw mut manual_dict),
                    vector_vector_u16::size(&raw const manual_dict),
                ),
            );
            __Cr_optional_function_fn_75944::op_assign(&raw mut (*this).manual_dict_provider_, nullopt);
        }
        &raw mut (*this).manual_dict_
    }
}

impl ContainerOfImplBase_80f1 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ContainerOfImplBase_1892 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ContainerOfImplBase_1da4 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ContainerOfImplBase_911b {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ContainerOfImplBase_c3e7 {
    pub const kPermanentDictMaxSize: usize = 512;
}

// Base class for associative container domains, such as Domain<std::set> and
// Domain<absl::flat_hash_map>; these container have a key_type, used for
// element access by key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl_map_string_Value_0029 {
    pub base: ContainerOfImplBase_7ef9,
}

impl rt::Destroy for AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl_map_string_Value_0029) {
        AssociativeContainerOfImpl_map_string_Value_0029::dtor(this)
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_27ecd(
        this: *mut Self,
        p1: *const Self,
    ) {
        ContainerOfImplBase_7ef9::internal_ctor_ContainerOfImplBase_7ef9_ref_3ac29(
            this as *mut ContainerOfImplBase_7ef9,
            p1 as *const ContainerOfImplBase_7ef9,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_map_string_Value_002_1b603(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_7ef9::internal_ctor_ContainerOfImplBase_7ef9_ref_440d2(
            this as *mut ContainerOfImplBase_7ef9,
            p1 as *mut ContainerOfImplBase_7ef9,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_7ef9::dtor(this as *mut ContainerOfImplBase_7ef9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    pub base: ContainerOfImplBase_9389,
}

impl rt::Destroy for AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32) {
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::dtor(this)
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__fdb7c(
        this: *mut Self,
        p1: *const Self,
    ) {
        ContainerOfImplBase_9389::internal_ctor_ContainerOfImplBase_9389_ref_93fab(
            this as *mut ContainerOfImplBase_9389,
            p1 as *const ContainerOfImplBase_9389,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_9389::internal_ctor_ContainerOfImplBase_9389_ref_416a3(
            this as *mut ContainerOfImplBase_9389,
            p1 as *mut ContainerOfImplBase_9389,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_9389::dtor(this as *mut ContainerOfImplBase_9389); }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut AggregateOfImpl_22b7) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_22b7);
            AggregateOfImpl_22b7::internal_ctor_AggregateOfImpl_22b7_ref_2f0f4(t_1.p(), inner);
            ContainerOfImplBase_7ef9::ctor(this as *mut ContainerOfImplBase_7ef9, t_1.live());
        }
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i32) {
        {
            rt::large_temp!(t_1, InRangeImpl_i32);
            InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
            ContainerOfImplBase_9389::ctor(this as *mut ContainerOfImplBase_9389, t_1.live());
        }
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_tuple_string_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_tuple_string_CopyableAny);
            DomainBase_83d0::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_83d0, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_tuple_string_CopyableAny::to_bool(&raw const seed) {
                list_tuple_string_CopyableAny::__Cr_ctor_list_tuple_string_CopyableAny_ref_782c7(
                    ret,
                    optional_list_tuple_string_CopyableAny::__Cr_op_deref_4af39(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_7ef9::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7ef9, prng);
        list_tuple_string_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        Self::Grow(this, ret, prng, size, 10000);
        if list_tuple_string_CopyableAny::size(ret)
            < ContainerOfImplBase_7ef9::min_size(this as *const ContainerOfImplBase_7ef9)
        {
            // We tried to make a container with the minimum specified size and we
            // could not after a lot of attempts. This could be caused by an
            // unsatisfiable domain, such as one where the minimum desired size is
            // greater than the number of unique `value_type` values that exist; for
            // example, a uint8_t has only 256 possible values, so we can't create
            // a std::set<uint8_t> whose size is greater than 256, as requested here:
            //
            //    SetOf(Arbitrary<uint8_t>()).WithMinSize(300)
            //
            // Abort the test and inform the user.
            {
                let mut t_2 = rt::room!(FormatSpecTemplate_655355_655355);
                let mut t_3 = rt::room!(usize);
                let mut t_4 = rt::room!(usize);
                rt::temp!(t_1, string);
                StrFormat_usize_usize(
                    t_1.p(),
                    {
                        t_2 = FormatSpecTemplate_655355_655355::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = ContainerOfImplBase_7ef9::min_size(this as *const ContainerOfImplBase_7ef9);
                        &raw const t_3
                    },
                    {
                        t_4 = list_tuple_string_CopyableAny::size(ret);
                        &raw const t_4
                    },
                );
                AbortInTest(t_1.live())
            }
        }
        _val.forget();
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_i32, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_i32);
            DomainBase_ee10::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_ee10, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_i32::to_bool(&raw const seed) {
                list_i32::__Cr_ctor_list_i32_ref_4abde(ret, optional_list_i32::__Cr_op_deref_f4ff7(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_9389::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_9389, prng);
        list_i32::ctor(ret);
        let _val = rt::guard(ret);
        Self::Grow(this, ret, prng, size, 10000);
        if list_i32::size(ret) < ContainerOfImplBase_9389::min_size(this as *const ContainerOfImplBase_9389) {
            // We tried to make a container with the minimum specified size and we
            // could not after a lot of attempts. This could be caused by an
            // unsatisfiable domain, such as one where the minimum desired size is
            // greater than the number of unique `value_type` values that exist; for
            // example, a uint8_t has only 256 possible values, so we can't create
            // a std::set<uint8_t> whose size is greater than 256, as requested here:
            //
            //    SetOf(Arbitrary<uint8_t>()).WithMinSize(300)
            //
            // Abort the test and inform the user.
            {
                let mut t_2 = rt::room!(FormatSpecTemplate_655355_655355);
                let mut t_3 = rt::room!(usize);
                let mut t_4 = rt::room!(usize);
                rt::temp!(t_1, string);
                StrFormat_usize_usize(
                    t_1.p(),
                    {
                        t_2 = FormatSpecTemplate_655355_655355::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                        &raw const t_2
                    },
                    {
                        t_3 = ContainerOfImplBase_9389::min_size(this as *const ContainerOfImplBase_9389);
                        &raw const t_3
                    },
                    {
                        t_4 = list_i32::size(ret);
                        &raw const t_4
                    },
                );
                AbortInTest(t_1.live())
            }
        }
        _val.forget();
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_tuple_string_CopyableAny, prng: BitGenRef) {
        let kFailuresAllowed: usize = 100;
        Self::Grow(this, val, prng, 1, kFailuresAllowed);
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_i32, prng: BitGenRef) {
        let kFailuresAllowed: usize = 100;
        Self::Grow(this, val, prng, 1, kFailuresAllowed);
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    // Try to grow `val` by `n` elements.
    #[inline]
    pub unsafe fn Grow(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        prng: BitGenRef,
        n: usize,
        mut failures_allowed: usize,
    ) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut real_value = rt::room!(map_string_Value);
        ContainerOfImplBase_7ef9::GetValue(&raw mut real_value, this as *const ContainerOfImplBase_7ef9, val);
        let _real_value = rt::guard(&raw mut real_value);
        let final_size: usize = map_string_Value::size(&raw const real_value).wrapping_add(n);
        while map_string_Value::size(&raw const real_value) < final_size {
            let mut new_element = rt::room!(tuple_string_CopyableAny);
            AggregateOfImpl_22b7::Init(&raw mut new_element, &raw mut (*this).base.inner_, prng);
            let _new_element = rt::guard(&raw mut new_element);
            if {
                rt::temp!(t_1, pair_string_Value);
                AggregateOfImpl_22b7::GetValue(t_1.p(), &raw const (*this).base.inner_, &raw const new_element);
                map_string_Value::insert_pair_string_Value_0(&raw mut real_value, t_1.live()).second
            } {
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(
                    val,
                    &raw mut new_element,
                );
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is_2 = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is_2 {
                    return;
                }
            }
        }
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Grow(this: *mut Self, val: *mut list_i32, prng: BitGenRef, n: usize, mut failures_allowed: usize) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut real_value = rt::room!(set_i32);
        ContainerOfImplBase_9389::GetValue(&raw mut real_value, this as *const ContainerOfImplBase_9389, val);
        let _real_value = rt::guard(&raw mut real_value);
        let final_size: usize = set_i32::size(&raw const real_value).wrapping_add(n);
        while set_i32::size(&raw const real_value) < final_size {
            let mut new_element = InRangeImpl_i32::Init(&raw mut (*this).base.inner_, prng);
            if set_i32::__Cr_insert_i32_ref_f43d0(
                &raw mut real_value,
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(&raw const (*this).base.inner_.base, new_element),
            )
            .second
            {
                list_i32::__Cr_push_back_i32_ref_5a43b(val, &raw mut new_element);
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is_1 = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is_1 {
                    return;
                }
            }
        }
    }
}

impl AssociativeContainerOfImpl_map_string_Value_0029 {
    // Try to mutate the element in `it`.
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        val: *mut list_tuple_string_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_fa09,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut original_element_list = rt::room!(list_tuple_string_CopyableAny);
        list_tuple_string_CopyableAny::ctor(&raw mut original_element_list);
        let _original_element_list = rt::guard(&raw mut original_element_list);
        list_tuple_string_CopyableAny::splice___list_const_iterator_86c4(
            &raw mut original_element_list,
            __list_const_iterator_86c4::new(list_tuple_string_CopyableAny::end(&raw mut original_element_list)),
            val,
            __list_const_iterator_86c4::new(it),
        );
        let mut real_value = rt::room!(map_string_Value);
        ContainerOfImplBase_7ef9::GetValue(&raw mut real_value, this as *const ContainerOfImplBase_7ef9, val);
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = rt::room!(tuple_string_CopyableAny);
            tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(
                &raw mut new_element,
                list_tuple_string_CopyableAny::front(&raw mut original_element_list),
            );
            let _new_element = rt::guard(&raw mut new_element);
            AggregateOfImpl_22b7::Mutate(
                &raw mut (*this).base.inner_,
                &raw mut new_element,
                prng,
                metadata,
                only_shrink,
            );
            if {
                rt::temp!(t_1, pair_string_Value);
                AggregateOfImpl_22b7::GetValue(t_1.p(), &raw const (*this).base.inner_, &raw const new_element);
                map_string_Value::insert_pair_string_Value_0(&raw mut real_value, t_1.live()).second
            } {
                list_tuple_string_CopyableAny::__Cr_push_back_tuple_string_CopyableAny_ref_c2223(
                    val,
                    &raw mut new_element,
                );
                return;
            } else {
                failures_allowed = failures_allowed.wrapping_sub(1);
            }
        }
        // Give up and put the element back.
        list_tuple_string_CopyableAny::splice(
            val,
            __list_const_iterator_86c4::new(list_tuple_string_CopyableAny::end(val)),
            &raw mut original_element_list,
        );
    }
}

impl AssociativeContainerOfImpl_set_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        val: *mut list_i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_i32_void_ptr,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut original_element_list = rt::room!(list_i32);
        list_i32::ctor(&raw mut original_element_list);
        let _original_element_list = rt::guard(&raw mut original_element_list);
        list_i32::splice___list_const_iterator_i32_void_ptr(
            &raw mut original_element_list,
            __list_const_iterator_i32_void_ptr::new(list_i32::end(&raw mut original_element_list)),
            val,
            __list_const_iterator_i32_void_ptr::new(it),
        );
        let mut real_value = rt::room!(set_i32);
        ContainerOfImplBase_9389::GetValue(&raw mut real_value, this as *const ContainerOfImplBase_9389, val);
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = *list_i32::front(&raw mut original_element_list);
            InRangeImpl_i32::Mutate(&raw mut (*this).base.inner_, &raw mut new_element, prng, metadata, only_shrink);
            if set_i32::__Cr_insert_i32_ref_f43d0(
                &raw mut real_value,
                &mut DomainBase_InRangeImpl_i32_i32::GetValue(&raw const (*this).base.inner_.base, new_element),
            )
            .second
            {
                list_i32::__Cr_push_back_i32_ref_5a43b(val, &raw mut new_element);
                return;
            } else {
                failures_allowed = failures_allowed.wrapping_sub(1);
            }
        }
        // Give up and put the element back.
        list_i32::splice(
            val,
            __list_const_iterator_i32_void_ptr::new(list_i32::end(val)),
            &raw mut original_element_list,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_727b {
    pub base: ContainerOfImplBase_80f1,
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_727b_ref_f4554(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_80f1::internal_ctor_ContainerOfImplBase_80f1_ref_3ea7c(
            this as *mut ContainerOfImplBase_80f1,
            p1 as *const ContainerOfImplBase_80f1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_727b_ref_89092(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_80f1::internal_ctor_ContainerOfImplBase_80f1_ref_80910(
            this as *mut ContainerOfImplBase_80f1,
            p1 as *mut ContainerOfImplBase_80f1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_80f1::dtor(this as *mut ContainerOfImplBase_80f1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_3606 {
    pub base: ContainerOfImplBase_1892,
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3606_ref_47cbe(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_1892::internal_ctor_ContainerOfImplBase_1892_ref_9af84(
            this as *mut ContainerOfImplBase_1892,
            p1 as *const ContainerOfImplBase_1892,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3606_ref_670b6(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_1892::internal_ctor_ContainerOfImplBase_1892_ref_00ae6(
            this as *mut ContainerOfImplBase_1892,
            p1 as *mut ContainerOfImplBase_1892,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_1892::dtor(this as *mut ContainerOfImplBase_1892); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_b9c3 {
    pub base: ContainerOfImplBase_69ee,
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b9c3_ref_af810(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_69ee::internal_ctor_ContainerOfImplBase_69ee_ref_22d68(
            this as *mut ContainerOfImplBase_69ee,
            p1 as *const ContainerOfImplBase_69ee,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b9c3_ref_974d0(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_69ee::internal_ctor_ContainerOfImplBase_69ee_ref_5ab97(
            this as *mut ContainerOfImplBase_69ee,
            p1 as *mut ContainerOfImplBase_69ee,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_69ee::dtor(this as *mut ContainerOfImplBase_69ee); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_4cf3 {
    pub base: ContainerOfImplBase_1da4,
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4cf3_ref_80aff(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_1da4::internal_ctor_ContainerOfImplBase_1da4_ref_10e09(
            this as *mut ContainerOfImplBase_1da4,
            p1 as *const ContainerOfImplBase_1da4,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4cf3_ref_28e05(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_1da4::internal_ctor_ContainerOfImplBase_1da4_ref_e2198(
            this as *mut ContainerOfImplBase_1da4,
            p1 as *mut ContainerOfImplBase_1da4,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_1da4::dtor(this as *mut ContainerOfImplBase_1da4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_d233 {
    pub base: ContainerOfImplBase_911b,
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_d233_ref_83ae6(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_911b::internal_ctor_ContainerOfImplBase_911b_ref_7d24b(
            this as *mut ContainerOfImplBase_911b,
            p1 as *const ContainerOfImplBase_911b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_d233_ref_1c039(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_911b::internal_ctor_ContainerOfImplBase_911b_ref_4e070(
            this as *mut ContainerOfImplBase_911b,
            p1 as *mut ContainerOfImplBase_911b,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_911b::dtor(this as *mut ContainerOfImplBase_911b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_03ff {
    pub base: ContainerOfImplBase_d4a7,
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_03ff_ref_6ad78(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_d4a7::internal_ctor_ContainerOfImplBase_d4a7_ref_fd23b(
            this as *mut ContainerOfImplBase_d4a7,
            p1 as *const ContainerOfImplBase_d4a7,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_03ff_ref_f0a3a(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_d4a7::internal_ctor_ContainerOfImplBase_d4a7_ref_7ad74(
            this as *mut ContainerOfImplBase_d4a7,
            p1 as *mut ContainerOfImplBase_d4a7,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_d4a7::dtor(this as *mut ContainerOfImplBase_d4a7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_83d6 {
    pub base: ContainerOfImplBase_128c,
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_83d6_ref_d51ff(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_128c::internal_ctor_ContainerOfImplBase_128c_ref_dee66(
            this as *mut ContainerOfImplBase_128c,
            p1 as *const ContainerOfImplBase_128c,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_83d6_ref_eb819(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_128c::internal_ctor_ContainerOfImplBase_128c_ref_6a369(
            this as *mut ContainerOfImplBase_128c,
            p1 as *mut ContainerOfImplBase_128c,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_128c::dtor(this as *mut ContainerOfImplBase_128c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_311b {
    pub base: ContainerOfImplBase_c3e7,
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_311b_ref_f05f3(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_c3e7::internal_ctor_ContainerOfImplBase_c3e7_ref_4a1c5(
            this as *mut ContainerOfImplBase_c3e7,
            p1 as *const ContainerOfImplBase_c3e7,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_311b_ref_b7fbe(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_c3e7::internal_ctor_ContainerOfImplBase_c3e7_ref_37253(
            this as *mut ContainerOfImplBase_c3e7,
            p1 as *mut ContainerOfImplBase_c3e7,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_c3e7::dtor(this as *mut ContainerOfImplBase_c3e7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_5552 {
    pub base: ContainerOfImplBase_4c38,
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_5552_ref_917ef(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_4c38::internal_ctor_ContainerOfImplBase_4c38_ref_5c6fe(
            this as *mut ContainerOfImplBase_4c38,
            p1 as *const ContainerOfImplBase_4c38,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_5552_ref_b8b18(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_4c38::internal_ctor_ContainerOfImplBase_4c38_ref_c54c7(
            this as *mut ContainerOfImplBase_4c38,
            p1 as *mut ContainerOfImplBase_4c38,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_4c38::dtor(this as *mut ContainerOfImplBase_4c38); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_4f32 {
    pub base: ContainerOfImplBase_0466,
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4f32_ref_a323a(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_0466::internal_ctor_ContainerOfImplBase_0466_ref_eb6e9(
            this as *mut ContainerOfImplBase_0466,
            p1 as *const ContainerOfImplBase_0466,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4f32_ref_d4053(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_0466::internal_ctor_ContainerOfImplBase_0466_ref_0fa5b(
            this as *mut ContainerOfImplBase_0466,
            p1 as *mut ContainerOfImplBase_0466,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_0466::dtor(this as *mut ContainerOfImplBase_0466); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_9174 {
    pub base: ContainerOfImplBase_2a4c,
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9174_ref_eb054(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_2a4c::internal_ctor_ContainerOfImplBase_2a4c_ref_59463(
            this as *mut ContainerOfImplBase_2a4c,
            p1 as *const ContainerOfImplBase_2a4c,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9174_ref_0c331(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_2a4c::internal_ctor_ContainerOfImplBase_2a4c_ref_f2ed7(
            this as *mut ContainerOfImplBase_2a4c,
            p1 as *mut ContainerOfImplBase_2a4c,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_2a4c::dtor(this as *mut ContainerOfImplBase_2a4c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_4045 {
    pub base: ContainerOfImplBase_89a0,
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4045_ref_5f373(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_89a0::internal_ctor_ContainerOfImplBase_89a0_ref_7f071(
            this as *mut ContainerOfImplBase_89a0,
            p1 as *const ContainerOfImplBase_89a0,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_4045_ref_5a476(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_89a0::internal_ctor_ContainerOfImplBase_89a0_ref_7145e(
            this as *mut ContainerOfImplBase_89a0,
            p1 as *mut ContainerOfImplBase_89a0,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_89a0::dtor(this as *mut ContainerOfImplBase_89a0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_8cc0 {
    pub base: ContainerOfImplBase_db18,
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8cc0_ref_1c652(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_db18::internal_ctor_ContainerOfImplBase_db18_ref_170a6(
            this as *mut ContainerOfImplBase_db18,
            p1 as *const ContainerOfImplBase_db18,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8cc0_ref_6ba17(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_db18::internal_ctor_ContainerOfImplBase_db18_ref_3900e(
            this as *mut ContainerOfImplBase_db18,
            p1 as *mut ContainerOfImplBase_db18,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_db18::dtor(this as *mut ContainerOfImplBase_db18); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_3e66 {
    pub base: ContainerOfImplBase_72c1,
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3e66_ref_440c3(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_72c1::internal_ctor_ContainerOfImplBase_72c1_ref_09cf6(
            this as *mut ContainerOfImplBase_72c1,
            p1 as *const ContainerOfImplBase_72c1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_3e66_ref_0a01d(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_72c1::internal_ctor_ContainerOfImplBase_72c1_ref_63cd2(
            this as *mut ContainerOfImplBase_72c1,
            p1 as *mut ContainerOfImplBase_72c1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_72c1::dtor(this as *mut ContainerOfImplBase_72c1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_af01 {
    pub base: ContainerOfImplBase_eb73,
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_af01_ref_3eba1(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_eb73::internal_ctor_ContainerOfImplBase_eb73_ref_a8348(
            this as *mut ContainerOfImplBase_eb73,
            p1 as *const ContainerOfImplBase_eb73,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_af01_ref_c37e2(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_eb73::internal_ctor_ContainerOfImplBase_eb73_ref_c6537(
            this as *mut ContainerOfImplBase_eb73,
            p1 as *mut ContainerOfImplBase_eb73,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_eb73::dtor(this as *mut ContainerOfImplBase_eb73); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_9b5e {
    pub base: ContainerOfImplBase_d0f4,
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9b5e_ref_5afbe(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_d0f4::internal_ctor_ContainerOfImplBase_d0f4_ref_d834a(
            this as *mut ContainerOfImplBase_d0f4,
            p1 as *const ContainerOfImplBase_d0f4,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_9b5e_ref_fdfeb(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_d0f4::internal_ctor_ContainerOfImplBase_d0f4_ref_888a4(
            this as *mut ContainerOfImplBase_d0f4,
            p1 as *mut ContainerOfImplBase_d0f4,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_d0f4::dtor(this as *mut ContainerOfImplBase_d0f4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_b436 {
    pub base: ContainerOfImplBase_806d,
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b436_ref_3facc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_806d::internal_ctor_ContainerOfImplBase_806d_ref_2552f(
            this as *mut ContainerOfImplBase_806d,
            p1 as *const ContainerOfImplBase_806d,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_b436_ref_07d2f(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_806d::internal_ctor_ContainerOfImplBase_806d_ref_5b531(
            this as *mut ContainerOfImplBase_806d,
            p1 as *mut ContainerOfImplBase_806d,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_806d::dtor(this as *mut ContainerOfImplBase_806d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_a286 {
    pub base: ContainerOfImplBase_4c63,
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a286_ref_62ce6(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_4c63::internal_ctor_ContainerOfImplBase_4c63_ref_7c6c7(
            this as *mut ContainerOfImplBase_4c63,
            p1 as *const ContainerOfImplBase_4c63,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a286_ref_00c93(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_4c63::internal_ctor_ContainerOfImplBase_4c63_ref_d024e(
            this as *mut ContainerOfImplBase_4c63,
            p1 as *mut ContainerOfImplBase_4c63,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_4c63::dtor(this as *mut ContainerOfImplBase_4c63); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_8242 {
    pub base: ContainerOfImplBase_7eda,
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8242_ref_80efc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_7eda::internal_ctor_ContainerOfImplBase_7eda_ref_f2dd3(
            this as *mut ContainerOfImplBase_7eda,
            p1 as *const ContainerOfImplBase_7eda,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_8242_ref_e70e3(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_7eda::internal_ctor_ContainerOfImplBase_7eda_ref_1658f(
            this as *mut ContainerOfImplBase_7eda,
            p1 as *mut ContainerOfImplBase_7eda,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_7eda::dtor(this as *mut ContainerOfImplBase_7eda); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_a70e {
    pub base: ContainerOfImplBase_3ae1,
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a70e_ref_6078f(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_3ae1::internal_ctor_ContainerOfImplBase_3ae1_ref_4160d(
            this as *mut ContainerOfImplBase_3ae1,
            p1 as *const ContainerOfImplBase_3ae1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_a70e_ref_c32ec(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_3ae1::internal_ctor_ContainerOfImplBase_3ae1_ref_ce040(
            this as *mut ContainerOfImplBase_3ae1,
            p1 as *mut ContainerOfImplBase_3ae1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_3ae1::dtor(this as *mut ContainerOfImplBase_3ae1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase_f4b8 {
    pub base: ContainerOfImplBase_3040,
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_f4b8_ref_212cc(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase_3040::internal_ctor_ContainerOfImplBase_3040_ref_9591f(
            this as *mut ContainerOfImplBase_3040,
            p1 as *const ContainerOfImplBase_3040,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImplBase_f4b8_ref_bd1d4(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase_3040::internal_ctor_ContainerOfImplBase_3040_ref_6ce3e(
            this as *mut ContainerOfImplBase_3040,
            p1 as *mut ContainerOfImplBase_3040,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContainerOfImplBase_3040::dtor(this as *mut ContainerOfImplBase_3040); }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { ContainerOfImplBase_80f1::ctor(this as *mut ContainerOfImplBase_80f1); }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i8) {
        {
            rt::large_temp!(t_1, InRangeImpl_i8);
            InRangeImpl_i8::internal_ctor_InRangeImpl_i8_ref_d4002(t_1.p(), inner);
            ContainerOfImplBase_1892::ctor(this as *mut ContainerOfImplBase_1892, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_Value) {
        {
            rt::temp!(t_1, Domain_Value);
            Domain_Value::ctor(t_1.p(), inner);
            ContainerOfImplBase_69ee::ctor(this as *mut ContainerOfImplBase_69ee, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut InRangeImpl_i32) {
        {
            rt::large_temp!(t_1, InRangeImpl_i32);
            InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
            ContainerOfImplBase_1da4::ctor(this as *mut ContainerOfImplBase_1da4, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut ArbitraryImpl_u8) {
        ContainerOfImplBase_911b::ctor(
            this as *mut ContainerOfImplBase_911b,
            &mut rt::scoped(ArbitraryImpl_u8::new_ArbitraryImpl_u8_ref(inner)).0,
        );
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67) {
        {
            rt::large_temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_69b67);
            internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_d4a7::ctor_MapImpl_Lambda_InRangeImpl_i8(
                this as *mut ContainerOfImplBase_d4a7,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_06ff) {
        {
            rt::large_temp!(t_1, MapImpl_Lambda_06ff);
            MapImpl_Lambda_06ff::internal_ctor_MapImpl_Lambda_06ff_ref_a0542(t_1.p(), inner);
            ContainerOfImplBase_128c::ctor(this as *mut ContainerOfImplBase_128c, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut ArbitraryImpl_u16) {
        ContainerOfImplBase_c3e7::ctor(
            this as *mut ContainerOfImplBase_c3e7,
            &mut rt::scoped(ArbitraryImpl_u16::new_ArbitraryImpl_u16_ref(inner)).0,
        );
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510) {
        {
            rt::large_temp!(t_1, internal_MapImpl_Lambda_InRangeImpl_i8_ff510);
            internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_4c38::ctor_MapImpl_Lambda_InRangeImpl_i8(
                this as *mut ContainerOfImplBase_4c38,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_3ac6) {
        {
            rt::large_temp!(t_1, MapImpl_Lambda_3ac6);
            MapImpl_Lambda_3ac6::internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(t_1.p(), inner);
            ContainerOfImplBase_0466::ctor(this as *mut ContainerOfImplBase_0466, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        inner: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_DriverActionSpec_3f17);
            AggregateOfImpl_DriverActionSpec_3f17::internal_ctor_AggregateOfImpl_DriverActionSpec_3f17_ref_eb7d8(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_2a4c::ctor_AggregateOfImpl_DriverActionSpec_3f17(
                this as *mut ContainerOfImplBase_2a4c,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_EdgeSpec_1_4dbe);
            AggregateOfImpl_EdgeSpec_1_4dbe::internal_ctor_AggregateOfImpl_EdgeSpec_1_4dbe_ref_415f0(t_1.p(), inner);
            ContainerOfImplBase_89a0::ctor_AggregateOfImpl_EdgeSpec_1_4dbe(
                this as *mut ContainerOfImplBase_89a0,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        inner: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_SourceModuleSpec_d111);
            AggregateOfImpl_SourceModuleSpec_d111::internal_ctor_AggregateOfImpl_SourceModuleSpec_d111_ref_d2495(
                t_1.p(),
                inner,
            );
            ContainerOfImplBase_db18::ctor_AggregateOfImpl_SourceModuleSpec_d111(
                this as *mut ContainerOfImplBase_db18,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut AggregateOfImpl_StmtSpec_1_041e) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_StmtSpec_1_041e);
            AggregateOfImpl_StmtSpec_1_041e::internal_ctor_AggregateOfImpl_StmtSpec_1_041e_ref_de6ab(t_1.p(), inner);
            ContainerOfImplBase_72c1::ctor_AggregateOfImpl_StmtSpec_1_041e(
                this as *mut ContainerOfImplBase_72c1,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut ElementOfImpl_SyntheticModuleKind) {
        ContainerOfImplBase_eb73::ctor_ElementOfImpl_SyntheticModuleKind(
            this as *mut ContainerOfImplBase_eb73,
            &mut rt::scoped(ElementOfImpl_SyntheticModuleKind::new(inner)).0,
        );
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_FuzzBinopOp) {
        {
            rt::temp!(t_1, Domain_FuzzBinopOp);
            Domain_FuzzBinopOp::ctor(t_1.p(), inner);
            ContainerOfImplBase_d0f4::ctor(this as *mut ContainerOfImplBase_d0f4, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut AggregateOfImpl_FieldType_1_661c) {
        {
            rt::large_temp!(t_1, AggregateOfImpl_FieldType_1_661c);
            AggregateOfImpl_FieldType_1_661c::internal_ctor_AggregateOfImpl_FieldType_1_661c_ref_99dff(t_1.p(), inner);
            ContainerOfImplBase_806d::ctor_AggregateOfImpl_FieldType_1_661c(
                this as *mut ContainerOfImplBase_806d,
                t_1.live(),
            );
        }
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut Domain_Module) {
        {
            rt::temp!(t_1, Domain_Module);
            Domain_Module::ctor(t_1.p(), inner);
            ContainerOfImplBase_4c63::ctor(this as *mut ContainerOfImplBase_4c63, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut OneOfImpl_8399) {
        {
            rt::large_temp!(t_1, OneOfImpl_8399);
            OneOfImpl_8399::internal_ctor_OneOfImpl_8399_ref_11e0f(t_1.p(), inner);
            ContainerOfImplBase_7eda::ctor(this as *mut ContainerOfImplBase_7eda, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_4042) {
        {
            rt::large_temp!(t_1, MapImpl_Lambda_4042);
            MapImpl_Lambda_4042::internal_ctor_MapImpl_Lambda_4042_ref_9cd71(t_1.p(), inner);
            ContainerOfImplBase_3ae1::ctor(this as *mut ContainerOfImplBase_3ae1, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, inner: *mut MapImpl_Lambda_5faa) {
        {
            rt::large_temp!(t_1, MapImpl_Lambda_5faa);
            MapImpl_Lambda_5faa::internal_ctor_MapImpl_Lambda_5faa_ref_79ced(t_1.p(), inner);
            ContainerOfImplBase_3040::ctor(this as *mut ContainerOfImplBase_3040, t_1.live());
        }
    }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn Init(ret: *mut string, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_string);
            DomainBase_9fdc::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_9fdc, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_string::__Cr_to_bool_const_a2d0d(&raw const seed) {
                string::__Cr_ctor_string_ref_366d5(ret, optional_string::__Cr_op_deref_925f3(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_80f1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_80f1, prng);
        string::ctor(ret);
        let _val = rt::guard(ret);
        while string::size(ret) < size {
            string::insert___wrap_iter_const_i8_ptr(
                ret,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(ret)),
                ArbitraryImpl_i8::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn Init(ret: *mut string, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_string);
            DomainBase_1034::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_1034, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_string::__Cr_to_bool_const_a2d0d(&raw const seed) {
                string::__Cr_ctor_string_ref_366d5(ret, optional_string::__Cr_op_deref_925f3(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_1892::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1892, prng);
        string::ctor(ret);
        let _val = rt::guard(ret);
        while string::size(ret) < size {
            string::insert___wrap_iter_const_i8_ptr(
                ret,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(ret)),
                InRangeImpl_i8::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            DomainBase_5dd0::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5dd0, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_33a0b(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_5c097(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_69ee::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_69ee, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert(
                    ret,
                    __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(ret)),
                    {
                        Domain_Value::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                )
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn Init(ret: *mut vector_i32, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_vector_i32);
            DomainBase_ca60::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_ca60, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_i32::to_bool(&raw const seed) {
                vector_i32::ctor_vector_i32_ref(ret, optional_vector_i32::__Cr_op_deref_54e38(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_1da4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1da4, prng);
        *ret = vector_i32::new();
        let _val = rt::guard(ret);
        while vector_i32::size(ret) < size {
            vector_i32::__Cr_insert___wrap_iter_const_i32_ptr_i32_ref_b5ef1(
                ret,
                __wrap_iter_const_i32_ptr::new_i32_ptr_0(vector_i32::end(ret)),
                &mut InRangeImpl_i32::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn Init(ret: *mut vector_u8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_vector_u8);
            DomainBase_1dfc::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_1dfc, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_u8::to_bool(&raw const seed) {
                vector_u8::ctor_vector_u8_ref(ret, optional_vector_u8::__Cr_op_deref_a1d8d(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_911b::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_911b, prng);
        *ret = vector_u8::new();
        let _val = rt::guard(ret);
        while vector_u8::size(ret) < size {
            vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_9acf3(
                ret,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
                &mut ArbitraryImpl_u8::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn Init(ret: *mut list_tuple_i8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_tuple_i8);
            DomainBase_5831::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5831, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_tuple_i8::to_bool(&raw const seed) {
                list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_58866(
                    ret,
                    optional_list_tuple_i8::__Cr_op_deref_68dd1(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d4a7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d4a7, prng);
        list_tuple_i8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_i8::size(ret) < size {
            list_tuple_i8::insert(
                ret,
                __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_ff33, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_33b6);
            DomainBase_70c2::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_70c2, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_33b6::to_bool(&raw const seed) {
                list_ff33::__Cr_ctor_list_ff33_ref_fee77(ret, optional_33b6::__Cr_op_deref_2248a(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_128c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_128c, prng);
        list_ff33::ctor(ret);
        let _val = rt::guard(ret);
        while list_ff33::size(ret) < size {
            list_ff33::insert(
                ret,
                __list_const_iterator_c0c8::new(list_ff33::end(ret)),
                &mut MapImpl_Lambda_06ff::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn Init(ret: *mut __Cr_vector_u16_afb8d, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_vector_u16);
            DomainBase_c53e::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_c53e, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_u16::to_bool(&raw const seed) {
                __Cr_vector_u16_afb8d::ctor_vector_u16_ref(
                    ret,
                    optional_vector_u16::__Cr_op_deref_21d82(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_c3e7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_c3e7, prng);
        *ret = __Cr_vector_u16_afb8d::new();
        let _val = rt::guard(ret);
        while __Cr_vector_u16_afb8d::size(ret) < size {
            __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_77c0e(
                ret,
                __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(__Cr_vector_u16_afb8d::end(ret)),
                &mut ArbitraryImpl_u16::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_tuple_i8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_tuple_i8);
            DomainBase_b453::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_b453, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_tuple_i8::to_bool(&raw const seed) {
                list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_58866(
                    ret,
                    optional_list_tuple_i8::__Cr_op_deref_68dd1(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c38::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c38, prng);
        list_tuple_i8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_i8::size(ret) < size {
            list_tuple_i8::insert(
                ret,
                __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(ret)),
                &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_ff33, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_33b6);
            DomainBase_861d::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_861d, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_33b6::to_bool(&raw const seed) {
                list_ff33::__Cr_ctor_list_ff33_ref_fee77(ret, optional_33b6::__Cr_op_deref_2248a(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_0466::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_0466, prng);
        list_ff33::ctor(ret);
        let _val = rt::guard(ret);
        while list_ff33::size(ret) < size {
            list_ff33::insert(
                ret,
                __list_const_iterator_c0c8::new(list_ff33::end(ret)),
                &mut MapImpl_Lambda_3ac6::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_tuple_ElementOfImplCorpusType_u8, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_9680);
            DomainBase_0ed8::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_0ed8, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_9680::to_bool(&raw const seed) {
                list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_bb26b(
                    ret,
                    optional_9680::__Cr_op_deref_5d6bd(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_2a4c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_2a4c, prng);
        list_tuple_ElementOfImplCorpusType_u8::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_ElementOfImplCorpusType_u8::size(ret) < size {
            list_tuple_ElementOfImplCorpusType_u8::insert(
                ret,
                __list_const_iterator_23ee::new(list_tuple_ElementOfImplCorpusType_u8::end(ret)),
                &mut AggregateOfImpl_DriverActionSpec_3f17::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_tuple_u8_ElementOfImplCorpusType, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_6b4b);
            DomainBase_5ae9::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5ae9, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_6b4b::to_bool(&raw const seed) {
                list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_fd1b6(
                    ret,
                    optional_6b4b::__Cr_op_deref_edc50(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_89a0::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_89a0, prng);
        list_tuple_u8_ElementOfImplCorpusType::ctor(ret);
        let _val = rt::guard(ret);
        while list_tuple_u8_ElementOfImplCorpusType::size(ret) < size {
            list_tuple_u8_ElementOfImplCorpusType::insert(
                ret,
                __list_const_iterator_d148::new(list_tuple_u8_ElementOfImplCorpusType::end(ret)),
                &mut AggregateOfImpl_EdgeSpec_1_4dbe::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_6dd3, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_233b);
            DomainBase_793b::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_793b, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_233b::to_bool(&raw const seed) {
                list_6dd3::__Cr_ctor_list_6dd3_ref_800f4(ret, optional_233b::__Cr_op_deref_85f13(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_db18::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_db18, prng);
        list_6dd3::ctor(ret);
        let _val = rt::guard(ret);
        while list_6dd3::size(ret) < size {
            {
                rt::temp!(t_1, tuple_5bd2);
                list_6dd3::insert(ret, __list_const_iterator_1e47::new(list_6dd3::end(ret)), {
                    AggregateOfImpl_SourceModuleSpec_d111::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                })
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_db77, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_1c55);
            DomainBase_e9ab::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e9ab, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_1c55::to_bool(&raw const seed) {
                list_db77::__Cr_ctor_list_db77_ref_e0488(ret, optional_1c55::__Cr_op_deref_12a76(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_72c1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_72c1, prng);
        list_db77::ctor(ret);
        let _val = rt::guard(ret);
        while list_db77::size(ret) < size {
            list_db77::insert(
                ret,
                __list_const_iterator_c263::new(list_db77::end(ret)),
                &mut AggregateOfImpl_StmtSpec_1_041e::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_ElementOfImplCorpusType, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_ElementOfImplCorpusType);
            DomainBase_e71a::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e71a, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_ElementOfImplCorpusType::to_bool(&raw const seed) {
                list_ElementOfImplCorpusType::__Cr_ctor_list_ElementOfImplCorpusType_ref_cfc24(
                    ret,
                    optional_list_ElementOfImplCorpusType::__Cr_op_deref_527f5(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_eb73::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_eb73, prng);
        list_ElementOfImplCorpusType::ctor(ret);
        let _val = rt::guard(ret);
        while list_ElementOfImplCorpusType::size(ret) < size {
            list_ElementOfImplCorpusType::insert(
                ret,
                __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(list_ElementOfImplCorpusType::end(ret)),
                &mut ElementOfImpl_SyntheticModuleKind::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn Init(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            domain_implementor_DomainBase_0147_00147::MaybeGetRandomSeed(
                &raw mut seed,
                this as *mut domain_implementor_DomainBase_0147_00147,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_33a0b(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_5c097(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d0f4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d0f4, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert(
                    ret,
                    __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(ret)),
                    {
                        Domain_FuzzBinopOp::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                )
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_c801, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_18f4);
            DomainBase_fff4::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_fff4, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_18f4::to_bool(&raw const seed) {
                list_c801::__Cr_ctor_list_c801_ref_da124(ret, optional_18f4::__Cr_op_deref_2ec5d(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_806d::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_806d, prng);
        list_c801::ctor(ret);
        let _val = rt::guard(ret);
        while list_c801::size(ret) < size {
            list_c801::insert(
                ret,
                __list_const_iterator_efa4::new(list_c801::end(ret)),
                &mut AggregateOfImpl_FieldType_1_661c::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_CopyableAny, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            DomainBase_8806::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_8806, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_33a0b(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_5c097(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c63::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c63, prng);
        list_CopyableAny::ctor(ret);
        let _val = rt::guard(ret);
        while list_CopyableAny::size(ret) < size {
            {
                rt::temp!(t_1, CopyableAny);
                list_CopyableAny::insert(
                    ret,
                    __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(ret)),
                    {
                        Domain_Module::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                        t_1.live()
                    },
                )
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_24c3, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_b3f1);
            DomainBase_b825::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_b825, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_b3f1::to_bool(&raw const seed) {
                list_24c3::__Cr_ctor_list_24c3_ref_889f8(ret, optional_b3f1::__Cr_op_deref_17ece(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_7eda::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7eda, prng);
        list_24c3::ctor(ret);
        let _val = rt::guard(ret);
        while list_24c3::size(ret) < size {
            {
                rt::temp!(t_1, variant_37e9);
                list_24c3::insert(ret, __list_const_iterator_5fba::new(list_24c3::end(ret)), {
                    OneOfImpl_8399::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                })
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn Init(ret: *mut list_c7b7, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_91ca);
            DomainBase_63e2::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_63e2, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_91ca::to_bool(&raw const seed) {
                list_c7b7::__Cr_ctor_list_c7b7_ref_a92b5(ret, optional_91ca::__Cr_op_deref_874b2(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_3ae1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3ae1, prng);
        list_c7b7::ctor(ret);
        let _val = rt::guard(ret);
        while list_c7b7::size(ret) < size {
            {
                rt::large_temp!(t_1, tuple_d73d);
                list_c7b7::insert(ret, __list_const_iterator_f75f::new(list_c7b7::end(ret)), {
                    MapImpl_Lambda_4042::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                })
            };
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn Init(ret: *mut list_98dd, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_7ca1);
            DomainBase_d883::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_d883, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_7ca1::to_bool(&raw const seed) {
                list_98dd::__Cr_ctor_list_98dd_ref_7b8ef(ret, optional_7ca1::__Cr_op_deref_b5ca7(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_3040::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3040, prng);
        list_98dd::ctor(ret);
        let _val = rt::guard(ret);
        while list_98dd::size(ret) < size {
            list_98dd::insert(
                ret,
                __list_const_iterator_f3ad::new(list_98dd::end(ret)),
                &mut MapImpl_Lambda_5faa::Init(&raw mut (*this).base.inner_, prng),
            );
        }
        _val.forget();
    }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_string,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_4785,
    ) {
        {
            let mut status_value = rt::room!(Status);
            domain_implementor_TraversalContext_306f_1306f::status(
                &raw mut status_value,
                ctx as *const domain_implementor_TraversalContext_306f_1306f,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_string::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if domain_implementor_TraversalContext_306f_1306f::IsResourceExhausted(
            ctx as *const domain_implementor_TraversalContext_306f_1306f,
        ) {
            if ContainerOfImplBase_80f1::min_size(this as *const ContainerOfImplBase_80f1) > 0 {
                domain_implementor_TraversalContext_306f_1306f::FailWithBudgetExceeded(
                    ctx as *mut domain_implementor_TraversalContext_306f_1306f,
                );
                {
                    rt::temp!(t_1, Status);
                    domain_implementor_TraversalContext_306f_1306f::status(
                        t_1.p(),
                        ctx as *const domain_implementor_TraversalContext_306f_1306f,
                    );
                    StatusOr_string::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, string);
                string::ctor(t_2.p());
                StatusOr_string::ctor_string_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_string);
            DomainBase_9fdc::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_9fdc, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_string::__Cr_to_bool_const_a2d0d(&raw const seed) {
                StatusOr_string::ctor_string_0(ret, optional_string::__Cr_op_deref_8257c(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_80f1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_80f1, prng);
        let mut val = rt::room!(string);
        string::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while string::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_i8);
            DomainBase_ArbitraryImpl_i8_i8::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_ArbitraryImpl_i8::new_d4e5(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_i8::ok(&raw const elem) {
                if string::size(&raw const val)
                    >= ContainerOfImplBase_80f1::min_size(this as *const ContainerOfImplBase_80f1)
                {
                    StatusOr_string::ctor_string_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_i8::status(t_3.p(), &raw mut elem);
                    StatusOr_string::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            string::insert___wrap_iter_const_i8_ptr(
                &raw mut val,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(&raw mut val)),
                *OperatorBase_i8::op_deref(&raw mut elem as *mut OperatorBase_i8),
            );
        }
        StatusOr_string::ctor_string_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_string,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_1a8f,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_db76::status(&raw mut status_value, ctx as *const TraversalContext_db76);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_string::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_db76::IsResourceExhausted(ctx as *const TraversalContext_db76) {
            if ContainerOfImplBase_1892::min_size(this as *const ContainerOfImplBase_1892) > 0 {
                TraversalContext_db76::FailWithBudgetExceeded(ctx as *mut TraversalContext_db76);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_db76::status(t_1.p(), ctx as *const TraversalContext_db76);
                    StatusOr_string::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, string);
                string::ctor(t_2.p());
                StatusOr_string::ctor_string_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_string);
            DomainBase_1034::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_1034, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_string::__Cr_to_bool_const_a2d0d(&raw const seed) {
                StatusOr_string::ctor_string_0(ret, optional_string::__Cr_op_deref_8257c(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_1892::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1892, prng);
        let mut val = rt::room!(string);
        string::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while string::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_i8);
            DomainBase_InRangeImpl_i8_i8::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_InRangeImpl_i8::new_cd57(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_i8::ok(&raw const elem) {
                if string::size(&raw const val)
                    >= ContainerOfImplBase_1892::min_size(this as *const ContainerOfImplBase_1892)
                {
                    StatusOr_string::ctor_string_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_i8::status(t_3.p(), &raw mut elem);
                    StatusOr_string::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            string::insert___wrap_iter_const_i8_ptr(
                &raw mut val,
                __wrap_iter_const_i8_ptr::new_i8_ptr_0(string::end(&raw mut val)),
                *OperatorBase_i8::op_deref(&raw mut elem as *mut OperatorBase_i8),
            );
        }
        StatusOr_string::ctor_string_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_3e62,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_4931::status(&raw mut status_value, ctx as *const TraversalContext_4931);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_4931::IsResourceExhausted(ctx as *const TraversalContext_4931) {
            if ContainerOfImplBase_69ee::min_size(this as *const ContainerOfImplBase_69ee) > 0 {
                TraversalContext_4931::FailWithBudgetExceeded(ctx as *mut TraversalContext_4931);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_4931::status(t_1.p(), ctx as *const TraversalContext_4931);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            DomainBase_5dd0::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5dd0, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_dcc9c(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_69ee::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_69ee, prng);
        let mut val = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_CopyableAny::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain_Value::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_Value::new_c278(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::ok(&raw const elem) {
                if list_CopyableAny::size(&raw const val)
                    >= ContainerOfImplBase_69ee::min_size(this as *const ContainerOfImplBase_69ee)
                {
                    StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::status(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert(
                &raw mut val,
                __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut val)),
                OperatorBase_CopyableAny::op_deref(&raw mut elem as *mut OperatorBase_CopyableAny),
            );
        }
        StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_vector_i32,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_cb86,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_20ec::status(&raw mut status_value, ctx as *const TraversalContext_20ec);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_i32::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_20ec::IsResourceExhausted(ctx as *const TraversalContext_20ec) {
            if ContainerOfImplBase_1da4::min_size(this as *const ContainerOfImplBase_1da4) > 0 {
                TraversalContext_20ec::FailWithBudgetExceeded(ctx as *mut TraversalContext_20ec);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_20ec::status(t_1.p(), ctx as *const TraversalContext_20ec);
                    StatusOr_vector_i32::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_i32::ctor_vector_i32_0(ret, &mut rt::scoped(vector_i32::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(optional_vector_i32);
            DomainBase_ca60::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_ca60, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_i32::to_bool(&raw const seed) {
                StatusOr_vector_i32::ctor_vector_i32_0(ret, optional_vector_i32::__Cr_op_deref_2af73(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_1da4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_1da4, prng);
        let mut val = vector_i32::new();
        let _val = rt::guard(&raw mut val);
        while vector_i32::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_i32);
            DomainBase_InRangeImpl_i32_i32::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_InRangeImpl_i32::new_afca(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_i32::ok(&raw const elem) {
                if vector_i32::size(&raw const val)
                    >= ContainerOfImplBase_1da4::min_size(this as *const ContainerOfImplBase_1da4)
                {
                    StatusOr_vector_i32::ctor_vector_i32_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr_i32::status(t_2.p(), &raw mut elem);
                    StatusOr_vector_i32::ctor_Status_0(ret, t_2.live());
                }
                return;
            }
            vector_i32::__Cr_insert___wrap_iter_const_i32_ptr_i32_ref_b5ef1(
                &raw mut val,
                __wrap_iter_const_i32_ptr::new_i32_ptr_0(vector_i32::end(&raw mut val)),
                OperatorBase_i32::op_deref(&raw mut elem as *mut OperatorBase_i32),
            );
        }
        StatusOr_vector_i32::ctor_vector_i32_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_vector_u8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_4243,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_04e5::status(&raw mut status_value, ctx as *const TraversalContext_04e5);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_u8::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_04e5::IsResourceExhausted(ctx as *const TraversalContext_04e5) {
            if ContainerOfImplBase_911b::min_size(this as *const ContainerOfImplBase_911b) > 0 {
                TraversalContext_04e5::FailWithBudgetExceeded(ctx as *mut TraversalContext_04e5);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_04e5::status(t_1.p(), ctx as *const TraversalContext_04e5);
                    StatusOr_vector_u8::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_u8::ctor_vector_u8_0(ret, &mut rt::scoped(vector_u8::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(optional_vector_u8);
            DomainBase_1dfc::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_1dfc, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_u8::to_bool(&raw const seed) {
                StatusOr_vector_u8::ctor_vector_u8_0(ret, optional_vector_u8::__Cr_op_deref_f9840(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_911b::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_911b, prng);
        let mut val = vector_u8::new();
        let _val = rt::guard(&raw mut val);
        while vector_u8::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_u8);
            DomainBase_ArbitraryImpl_u8_u8::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_ArbitraryImpl_u8::new_69ce(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_u8::ok(&raw const elem) {
                if vector_u8::size(&raw const val)
                    >= ContainerOfImplBase_911b::min_size(this as *const ContainerOfImplBase_911b)
                {
                    StatusOr_vector_u8::ctor_vector_u8_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr_u8::status(t_2.p(), &raw mut elem);
                    StatusOr_vector_u8::ctor_Status_0(ret, t_2.live());
                }
                return;
            }
            vector_u8::__Cr_insert___wrap_iter_const_u8_ptr_u8_ref_9acf3(
                &raw mut val,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut val)),
                OperatorBase_u8::op_deref(&raw mut elem as *mut OperatorBase_u8),
            );
        }
        StatusOr_vector_u8::ctor_vector_u8_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_tuple_i8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_2094,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_9371::status(&raw mut status_value, ctx as *const TraversalContext_9371);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_tuple_i8::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_9371::IsResourceExhausted(ctx as *const TraversalContext_9371) {
            if ContainerOfImplBase_d4a7::min_size(this as *const ContainerOfImplBase_d4a7) > 0 {
                TraversalContext_9371::FailWithBudgetExceeded(ctx as *mut TraversalContext_9371);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_9371::status(t_1.p(), ctx as *const TraversalContext_9371);
                    StatusOr_list_tuple_i8::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_i8);
                list_tuple_i8::ctor(t_2.p());
                StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_tuple_i8);
            DomainBase_5831::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5831, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_tuple_i8::to_bool(&raw const seed) {
                StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(
                    ret,
                    optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d4a7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d4a7, prng);
        let mut val = rt::room!(list_tuple_i8);
        list_tuple_i8::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_tuple_i8::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_tuple_i8);
            DomainBase_97b8::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729::new_76cd(
                    ctx,
                ))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_i8::ok(&raw const elem) {
                if list_tuple_i8::size(&raw const val)
                    >= ContainerOfImplBase_d4a7::min_size(this as *const ContainerOfImplBase_d4a7)
                {
                    StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_i8::status(t_3.p(), &raw mut elem);
                    StatusOr_list_tuple_i8::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_tuple_i8::insert(
                &raw mut val,
                __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(&raw mut val)),
                OperatorBase_tuple_i8::op_deref(&raw mut elem as *mut OperatorBase_tuple_i8),
            );
        }
        StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_abb4,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_788b,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_0882::status(&raw mut status_value, ctx as *const TraversalContext_0882);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_abb4::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_0882::IsResourceExhausted(ctx as *const TraversalContext_0882) {
            if ContainerOfImplBase_128c::min_size(this as *const ContainerOfImplBase_128c) > 0 {
                TraversalContext_0882::FailWithBudgetExceeded(ctx as *mut TraversalContext_0882);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_0882::status(t_1.p(), ctx as *const TraversalContext_0882);
                    StatusOr_abb4::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ff33);
                list_ff33::ctor(t_2.p());
                StatusOr_abb4::ctor_8b2f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_33b6);
            DomainBase_70c2::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_70c2, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_33b6::to_bool(&raw const seed) {
                StatusOr_abb4::ctor_8b2f(ret, optional_33b6::__Cr_op_deref_f2c4a(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_128c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_128c, prng);
        let mut val = rt::room!(list_ff33);
        list_ff33::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_ff33::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_feb7);
            DomainBase_8c62::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_0965::new_282a(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_feb7::ok(&raw const elem) {
                if list_ff33::size(&raw const val)
                    >= ContainerOfImplBase_128c::min_size(this as *const ContainerOfImplBase_128c)
                {
                    StatusOr_abb4::ctor_8b2f(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_feb7::status(t_3.p(), &raw mut elem);
                    StatusOr_abb4::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_ff33::insert(
                &raw mut val,
                __list_const_iterator_c0c8::new(list_ff33::end(&raw mut val)),
                OperatorBase_f496::op_deref(&raw mut elem as *mut OperatorBase_f496),
            );
        }
        StatusOr_abb4::ctor_8b2f(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_vector_u16,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_b5e0,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_6eae::status(&raw mut status_value, ctx as *const TraversalContext_6eae);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_vector_u16::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_6eae::IsResourceExhausted(ctx as *const TraversalContext_6eae) {
            if ContainerOfImplBase_c3e7::min_size(this as *const ContainerOfImplBase_c3e7) > 0 {
                TraversalContext_6eae::FailWithBudgetExceeded(ctx as *mut TraversalContext_6eae);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_6eae::status(t_1.p(), ctx as *const TraversalContext_6eae);
                    StatusOr_vector_u16::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            StatusOr_vector_u16::ctor_vector_u16_0(ret, &mut rt::scoped(__Cr_vector_u16_afb8d::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(optional_vector_u16);
            DomainBase_c53e::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_c53e, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_vector_u16::to_bool(&raw const seed) {
                StatusOr_vector_u16::ctor_vector_u16_0(ret, optional_vector_u16::__Cr_op_deref_eb11f(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_c3e7::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_c3e7, prng);
        let mut val = __Cr_vector_u16_afb8d::new();
        let _val = rt::guard(&raw mut val);
        while __Cr_vector_u16_afb8d::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_u16);
            DomainBase_ArbitraryImpl_u16_u16::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_ArbitraryImpl_u16::new_676f(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_u16::ok(&raw const elem) {
                if __Cr_vector_u16_afb8d::size(&raw const val)
                    >= ContainerOfImplBase_c3e7::min_size(this as *const ContainerOfImplBase_c3e7)
                {
                    StatusOr_vector_u16::ctor_vector_u16_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_2, Status);
                    StatusOr_u16::status(t_2.p(), &raw mut elem);
                    StatusOr_vector_u16::ctor_Status_0(ret, t_2.live());
                }
                return;
            }
            __Cr_vector_u16_afb8d::__Cr_insert___wrap_iter_const_u16_ptr_u16_ref_77c0e(
                &raw mut val,
                __Cr___wrap_iter_const_u16_ptr_b8fd7::new_u16_ptr_0(__Cr_vector_u16_afb8d::end(&raw mut val)),
                OperatorBase_u16::op_deref(&raw mut elem as *mut OperatorBase_u16),
            );
        }
        StatusOr_vector_u16::ctor_vector_u16_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_tuple_i8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_5df7,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_194b::status(&raw mut status_value, ctx as *const TraversalContext_194b);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_tuple_i8::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_194b::IsResourceExhausted(ctx as *const TraversalContext_194b) {
            if ContainerOfImplBase_4c38::min_size(this as *const ContainerOfImplBase_4c38) > 0 {
                TraversalContext_194b::FailWithBudgetExceeded(ctx as *mut TraversalContext_194b);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_194b::status(t_1.p(), ctx as *const TraversalContext_194b);
                    StatusOr_list_tuple_i8::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_i8);
                list_tuple_i8::ctor(t_2.p());
                StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_tuple_i8);
            DomainBase_b453::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_b453, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_tuple_i8::to_bool(&raw const seed) {
                StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(
                    ret,
                    optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c38::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c38, prng);
        let mut val = rt::room!(list_tuple_i8);
        list_tuple_i8::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_tuple_i8::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_tuple_i8);
            DomainBase_2aef::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033::new_7ba8(
                    ctx,
                ))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_i8::ok(&raw const elem) {
                if list_tuple_i8::size(&raw const val)
                    >= ContainerOfImplBase_4c38::min_size(this as *const ContainerOfImplBase_4c38)
                {
                    StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_i8::status(t_3.p(), &raw mut elem);
                    StatusOr_list_tuple_i8::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_tuple_i8::insert(
                &raw mut val,
                __list_const_iterator_tuple_i8_void_ptr::new(list_tuple_i8::end(&raw mut val)),
                OperatorBase_tuple_i8::op_deref(&raw mut elem as *mut OperatorBase_tuple_i8),
            );
        }
        StatusOr_list_tuple_i8::ctor_list_tuple_i8_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_abb4,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_bb23,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_1e8a::status(&raw mut status_value, ctx as *const TraversalContext_1e8a);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_abb4::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_1e8a::IsResourceExhausted(ctx as *const TraversalContext_1e8a) {
            if ContainerOfImplBase_0466::min_size(this as *const ContainerOfImplBase_0466) > 0 {
                TraversalContext_1e8a::FailWithBudgetExceeded(ctx as *mut TraversalContext_1e8a);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_1e8a::status(t_1.p(), ctx as *const TraversalContext_1e8a);
                    StatusOr_abb4::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ff33);
                list_ff33::ctor(t_2.p());
                StatusOr_abb4::ctor_8b2f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_33b6);
            DomainBase_861d::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_861d, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_33b6::to_bool(&raw const seed) {
                StatusOr_abb4::ctor_8b2f(ret, optional_33b6::__Cr_op_deref_f2c4a(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_0466::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_0466, prng);
        let mut val = rt::room!(list_ff33);
        list_ff33::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_ff33::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_feb7);
            DomainBase_7676::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_687d::new_aa51(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_feb7::ok(&raw const elem) {
                if list_ff33::size(&raw const val)
                    >= ContainerOfImplBase_0466::min_size(this as *const ContainerOfImplBase_0466)
                {
                    StatusOr_abb4::ctor_8b2f(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_feb7::status(t_3.p(), &raw mut elem);
                    StatusOr_abb4::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_ff33::insert(
                &raw mut val,
                __list_const_iterator_c0c8::new(list_ff33::end(&raw mut val)),
                OperatorBase_f496::op_deref(&raw mut elem as *mut OperatorBase_f496),
            );
        }
        StatusOr_abb4::ctor_8b2f(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_4c5d,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_67f1,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_4863::status(&raw mut status_value, ctx as *const TraversalContext_4863);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_4c5d::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_4863::IsResourceExhausted(ctx as *const TraversalContext_4863) {
            if ContainerOfImplBase_2a4c::min_size(this as *const ContainerOfImplBase_2a4c) > 0 {
                TraversalContext_4863::FailWithBudgetExceeded(ctx as *mut TraversalContext_4863);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_4863::status(t_1.p(), ctx as *const TraversalContext_4863);
                    StatusOr_4c5d::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_ElementOfImplCorpusType_u8);
                list_tuple_ElementOfImplCorpusType_u8::ctor(t_2.p());
                StatusOr_4c5d::ctor_af32(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_9680);
            DomainBase_0ed8::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_0ed8, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_9680::to_bool(&raw const seed) {
                StatusOr_4c5d::ctor_af32(ret, optional_9680::__Cr_op_deref_6c078(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_2a4c::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_2a4c, prng);
        let mut val = rt::room!(list_tuple_ElementOfImplCorpusType_u8);
        list_tuple_ElementOfImplCorpusType_u8::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_tuple_ElementOfImplCorpusType_u8::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_tuple_ElementOfImplCorpusType_u8);
            AggregateOfImpl_DriverActionSpec_3f17::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_9755::new_50da(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_ElementOfImplCorpusType_u8::ok(&raw const elem) {
                if list_tuple_ElementOfImplCorpusType_u8::size(&raw const val)
                    >= ContainerOfImplBase_2a4c::min_size(this as *const ContainerOfImplBase_2a4c)
                {
                    StatusOr_4c5d::ctor_af32(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_ElementOfImplCorpusType_u8::status(t_3.p(), &raw mut elem);
                    StatusOr_4c5d::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_tuple_ElementOfImplCorpusType_u8::insert(
                &raw mut val,
                __list_const_iterator_23ee::new(list_tuple_ElementOfImplCorpusType_u8::end(&raw mut val)),
                OperatorBase_tuple_ElementOfImplCorpusType_u8::op_deref(
                    &raw mut elem as *mut OperatorBase_tuple_ElementOfImplCorpusType_u8,
                ),
            );
        }
        StatusOr_4c5d::ctor_af32(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_bec1,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_d64b,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_c2ad::status(&raw mut status_value, ctx as *const TraversalContext_c2ad);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bec1::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_c2ad::IsResourceExhausted(ctx as *const TraversalContext_c2ad) {
            if ContainerOfImplBase_89a0::min_size(this as *const ContainerOfImplBase_89a0) > 0 {
                TraversalContext_c2ad::FailWithBudgetExceeded(ctx as *mut TraversalContext_c2ad);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_c2ad::status(t_1.p(), ctx as *const TraversalContext_c2ad);
                    StatusOr_bec1::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_tuple_u8_ElementOfImplCorpusType);
                list_tuple_u8_ElementOfImplCorpusType::ctor(t_2.p());
                StatusOr_bec1::ctor_8ba5(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_6b4b);
            DomainBase_5ae9::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5ae9, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_6b4b::to_bool(&raw const seed) {
                StatusOr_bec1::ctor_8ba5(ret, optional_6b4b::__Cr_op_deref_020f4(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_89a0::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_89a0, prng);
        let mut val = rt::room!(list_tuple_u8_ElementOfImplCorpusType);
        list_tuple_u8_ElementOfImplCorpusType::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_tuple_u8_ElementOfImplCorpusType::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_tuple_u8_ElementOfImplCorpusType);
            AggregateOfImpl_EdgeSpec_1_4dbe::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_e67d::new_069a(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_tuple_u8_ElementOfImplCorpusType::ok(&raw const elem) {
                if list_tuple_u8_ElementOfImplCorpusType::size(&raw const val)
                    >= ContainerOfImplBase_89a0::min_size(this as *const ContainerOfImplBase_89a0)
                {
                    StatusOr_bec1::ctor_8ba5(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_tuple_u8_ElementOfImplCorpusType::status(t_3.p(), &raw mut elem);
                    StatusOr_bec1::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_tuple_u8_ElementOfImplCorpusType::insert(
                &raw mut val,
                __list_const_iterator_d148::new(list_tuple_u8_ElementOfImplCorpusType::end(&raw mut val)),
                OperatorBase_tuple_u8_ElementOfImplCorpusType::op_deref(
                    &raw mut elem as *mut OperatorBase_tuple_u8_ElementOfImplCorpusType,
                ),
            );
        }
        StatusOr_bec1::ctor_8ba5(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_3c9e,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_3c3e,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_92ca::status(&raw mut status_value, ctx as *const TraversalContext_92ca);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_3c9e::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_92ca::IsResourceExhausted(ctx as *const TraversalContext_92ca) {
            if ContainerOfImplBase_db18::min_size(this as *const ContainerOfImplBase_db18) > 0 {
                TraversalContext_92ca::FailWithBudgetExceeded(ctx as *mut TraversalContext_92ca);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_92ca::status(t_1.p(), ctx as *const TraversalContext_92ca);
                    StatusOr_3c9e::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_6dd3);
                list_6dd3::ctor(t_2.p());
                StatusOr_3c9e::ctor_751d(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_233b);
            DomainBase_793b::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_793b, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_233b::to_bool(&raw const seed) {
                StatusOr_3c9e::ctor_751d(ret, optional_233b::__Cr_op_deref_7aba9(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_db18::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_db18, prng);
        let mut val = rt::room!(list_6dd3);
        list_6dd3::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_6dd3::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_bae4);
            AggregateOfImpl_SourceModuleSpec_d111::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_af53::new_3c80(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_bae4::ok(&raw const elem) {
                if list_6dd3::size(&raw const val)
                    >= ContainerOfImplBase_db18::min_size(this as *const ContainerOfImplBase_db18)
                {
                    StatusOr_3c9e::ctor_751d(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_bae4::status(t_3.p(), &raw mut elem);
                    StatusOr_3c9e::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_6dd3::insert(
                &raw mut val,
                __list_const_iterator_1e47::new(list_6dd3::end(&raw mut val)),
                OperatorBase_90a5::op_deref(&raw mut elem as *mut OperatorBase_90a5),
            );
        }
        StatusOr_3c9e::ctor_751d(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_47b1,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_dd4c,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_02b1::status(&raw mut status_value, ctx as *const TraversalContext_02b1);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_47b1::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_02b1::IsResourceExhausted(ctx as *const TraversalContext_02b1) {
            if ContainerOfImplBase_72c1::min_size(this as *const ContainerOfImplBase_72c1) > 0 {
                TraversalContext_02b1::FailWithBudgetExceeded(ctx as *mut TraversalContext_02b1);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_02b1::status(t_1.p(), ctx as *const TraversalContext_02b1);
                    StatusOr_47b1::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_db77);
                list_db77::ctor(t_2.p());
                StatusOr_47b1::ctor_522c(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_1c55);
            DomainBase_e9ab::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e9ab, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_1c55::to_bool(&raw const seed) {
                StatusOr_47b1::ctor_522c(ret, optional_1c55::__Cr_op_deref_431a0(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_72c1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_72c1, prng);
        let mut val = rt::room!(list_db77);
        list_db77::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_db77::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_cd92);
            AggregateOfImpl_StmtSpec_1_041e::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_4274::new_7a70(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_cd92::ok(&raw const elem) {
                if list_db77::size(&raw const val)
                    >= ContainerOfImplBase_72c1::min_size(this as *const ContainerOfImplBase_72c1)
                {
                    StatusOr_47b1::ctor_522c(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_cd92::status(t_3.p(), &raw mut elem);
                    StatusOr_47b1::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_db77::insert(
                &raw mut val,
                __list_const_iterator_c263::new(list_db77::end(&raw mut val)),
                OperatorBase_dff0::op_deref(&raw mut elem as *mut OperatorBase_dff0),
            );
        }
        StatusOr_47b1::ctor_522c(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_ElementOfImplCorpusType,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_d169,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_fc75::status(&raw mut status_value, ctx as *const TraversalContext_fc75);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_ElementOfImplCorpusType::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_fc75::IsResourceExhausted(ctx as *const TraversalContext_fc75) {
            if ContainerOfImplBase_eb73::min_size(this as *const ContainerOfImplBase_eb73) > 0 {
                TraversalContext_fc75::FailWithBudgetExceeded(ctx as *mut TraversalContext_fc75);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_fc75::status(t_1.p(), ctx as *const TraversalContext_fc75);
                    StatusOr_list_ElementOfImplCorpusType::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_ElementOfImplCorpusType);
                list_ElementOfImplCorpusType::ctor(t_2.p());
                StatusOr_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_ElementOfImplCorpusType);
            DomainBase_e71a::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e71a, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_ElementOfImplCorpusType::to_bool(&raw const seed) {
                StatusOr_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(
                    ret,
                    optional_list_ElementOfImplCorpusType::__Cr_op_deref_43c79(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_eb73::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_eb73, prng);
        let mut val = rt::room!(list_ElementOfImplCorpusType);
        list_ElementOfImplCorpusType::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_ElementOfImplCorpusType::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_ElementOfImplCorpusType);
            DomainBase_9756::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_5a64::new_2951(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_ElementOfImplCorpusType::ok(&raw const elem) {
                if list_ElementOfImplCorpusType::size(&raw const val)
                    >= ContainerOfImplBase_eb73::min_size(this as *const ContainerOfImplBase_eb73)
                {
                    StatusOr_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_ElementOfImplCorpusType::status(t_3.p(), &raw mut elem);
                    StatusOr_list_ElementOfImplCorpusType::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_ElementOfImplCorpusType::insert(
                &raw mut val,
                __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(list_ElementOfImplCorpusType::end(
                    &raw mut val,
                )),
                OperatorBase_ElementOfImplCorpusType::op_deref(
                    &raw mut elem as *mut OperatorBase_ElementOfImplCorpusType,
                ),
            );
        }
        StatusOr_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_252e,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_ae3c::status(&raw mut status_value, ctx as *const TraversalContext_ae3c);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_ae3c::IsResourceExhausted(ctx as *const TraversalContext_ae3c) {
            if ContainerOfImplBase_d0f4::min_size(this as *const ContainerOfImplBase_d0f4) > 0 {
                TraversalContext_ae3c::FailWithBudgetExceeded(ctx as *mut TraversalContext_ae3c);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_ae3c::status(t_1.p(), ctx as *const TraversalContext_ae3c);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            domain_implementor_DomainBase_0147_00147::MaybeGetRandomSeed(
                &raw mut seed,
                this as *mut domain_implementor_DomainBase_0147_00147,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_dcc9c(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_d0f4::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_d0f4, prng);
        let mut val = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_CopyableAny::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain_FuzzBinopOp::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_FuzzBinopOp::new_2a28(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::ok(&raw const elem) {
                if list_CopyableAny::size(&raw const val)
                    >= ContainerOfImplBase_d0f4::min_size(this as *const ContainerOfImplBase_d0f4)
                {
                    StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::status(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert(
                &raw mut val,
                __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut val)),
                OperatorBase_CopyableAny::op_deref(&raw mut elem as *mut OperatorBase_CopyableAny),
            );
        }
        StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_bd8f,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_842d,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_74b9::status(&raw mut status_value, ctx as *const TraversalContext_74b9);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bd8f::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_74b9::IsResourceExhausted(ctx as *const TraversalContext_74b9) {
            if ContainerOfImplBase_806d::min_size(this as *const ContainerOfImplBase_806d) > 0 {
                TraversalContext_74b9::FailWithBudgetExceeded(ctx as *mut TraversalContext_74b9);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_74b9::status(t_1.p(), ctx as *const TraversalContext_74b9);
                    StatusOr_bd8f::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_c801);
                list_c801::ctor(t_2.p());
                StatusOr_bd8f::ctor_745b(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_18f4);
            DomainBase_fff4::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_fff4, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_18f4::to_bool(&raw const seed) {
                StatusOr_bd8f::ctor_745b(ret, optional_18f4::__Cr_op_deref_8fa44(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_806d::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_806d, prng);
        let mut val = rt::room!(list_c801);
        list_c801::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_c801::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_02d2);
            AggregateOfImpl_FieldType_1_661c::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_234f::new_7a4a(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_02d2::ok(&raw const elem) {
                if list_c801::size(&raw const val)
                    >= ContainerOfImplBase_806d::min_size(this as *const ContainerOfImplBase_806d)
                {
                    StatusOr_bd8f::ctor_745b(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_02d2::status(t_3.p(), &raw mut elem);
                    StatusOr_bd8f::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_c801::insert(
                &raw mut val,
                __list_const_iterator_efa4::new(list_c801::end(&raw mut val)),
                OperatorBase_a996::op_deref(&raw mut elem as *mut OperatorBase_a996),
            );
        }
        StatusOr_bd8f::ctor_745b(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_list_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_e249,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_621a::status(&raw mut status_value, ctx as *const TraversalContext_621a);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_list_CopyableAny::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_621a::IsResourceExhausted(ctx as *const TraversalContext_621a) {
            if ContainerOfImplBase_4c63::min_size(this as *const ContainerOfImplBase_4c63) > 0 {
                TraversalContext_621a::FailWithBudgetExceeded(ctx as *mut TraversalContext_621a);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_621a::status(t_1.p(), ctx as *const TraversalContext_621a);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_CopyableAny);
                list_CopyableAny::ctor(t_2.p());
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_list_CopyableAny);
            DomainBase_8806::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_8806, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_list_CopyableAny::to_bool(&raw const seed) {
                StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(
                    ret,
                    optional_list_CopyableAny::__Cr_op_deref_dcc9c(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase_4c63::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_4c63, prng);
        let mut val = rt::room!(list_CopyableAny);
        list_CopyableAny::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_CopyableAny::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_CopyableAny);
            Domain_Module::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_,
                prng,
                &mut rt::scoped(InitTraversalContext_Domain_Module::new_d7a7(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_CopyableAny::ok(&raw const elem) {
                if list_CopyableAny::size(&raw const val)
                    >= ContainerOfImplBase_4c63::min_size(this as *const ContainerOfImplBase_4c63)
                {
                    StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_CopyableAny::status(t_3.p(), &raw mut elem);
                    StatusOr_list_CopyableAny::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_CopyableAny::insert(
                &raw mut val,
                __list_const_iterator_CopyableAny_void_ptr::new(list_CopyableAny::end(&raw mut val)),
                OperatorBase_CopyableAny::op_deref(&raw mut elem as *mut OperatorBase_CopyableAny),
            );
        }
        StatusOr_list_CopyableAny::ctor_list_CopyableAny_0(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_81aa,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_ce8f,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_a930::status(&raw mut status_value, ctx as *const TraversalContext_a930);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_81aa::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_a930::IsResourceExhausted(ctx as *const TraversalContext_a930) {
            if ContainerOfImplBase_7eda::min_size(this as *const ContainerOfImplBase_7eda) > 0 {
                TraversalContext_a930::FailWithBudgetExceeded(ctx as *mut TraversalContext_a930);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_a930::status(t_1.p(), ctx as *const TraversalContext_a930);
                    StatusOr_81aa::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_24c3);
                list_24c3::ctor(t_2.p());
                StatusOr_81aa::ctor_86da(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_b3f1);
            DomainBase_b825::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_b825, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_b3f1::to_bool(&raw const seed) {
                StatusOr_81aa::ctor_86da(ret, optional_b3f1::__Cr_op_deref_77972(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_7eda::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_7eda, prng);
        let mut val = rt::room!(list_24c3);
        list_24c3::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_24c3::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_068a);
            DomainBase_9140::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_13b0::new_79d1(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_068a::ok(&raw const elem) {
                if list_24c3::size(&raw const val)
                    >= ContainerOfImplBase_7eda::min_size(this as *const ContainerOfImplBase_7eda)
                {
                    StatusOr_81aa::ctor_86da(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_068a::status(t_3.p(), &raw mut elem);
                    StatusOr_81aa::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_24c3::insert(
                &raw mut val,
                __list_const_iterator_5fba::new(list_24c3::end(&raw mut val)),
                OperatorBase_d81c::op_deref(&raw mut elem as *mut OperatorBase_d81c),
            );
        }
        StatusOr_81aa::ctor_86da(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_66a2,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_5681,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_964e::status(&raw mut status_value, ctx as *const TraversalContext_964e);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_66a2::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_964e::IsResourceExhausted(ctx as *const TraversalContext_964e) {
            if ContainerOfImplBase_3ae1::min_size(this as *const ContainerOfImplBase_3ae1) > 0 {
                TraversalContext_964e::FailWithBudgetExceeded(ctx as *mut TraversalContext_964e);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_964e::status(t_1.p(), ctx as *const TraversalContext_964e);
                    StatusOr_66a2::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_c7b7);
                list_c7b7::ctor(t_2.p());
                StatusOr_66a2::ctor_30cd(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_91ca);
            DomainBase_63e2::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_63e2, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_91ca::to_bool(&raw const seed) {
                StatusOr_66a2::ctor_30cd(ret, optional_91ca::__Cr_op_deref_84784(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_3ae1::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3ae1, prng);
        let mut val = rt::room!(list_c7b7);
        list_c7b7::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_c7b7::size(&raw const val) < size {
            rt::large!(elem, StatusOr_e301);
            DomainBase_0266::InitWithTraversalCtx(
                elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_e1fe::new_a3a2(ctx)).0,
            );
            let _elem = rt::guard(elem);
            if !StatusOr_e301::ok(elem) {
                if list_c7b7::size(&raw const val)
                    >= ContainerOfImplBase_3ae1::min_size(this as *const ContainerOfImplBase_3ae1)
                {
                    StatusOr_66a2::ctor_30cd(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_e301::status(t_3.p(), elem);
                    StatusOr_66a2::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_c7b7::insert(
                &raw mut val,
                __list_const_iterator_f75f::new(list_c7b7::end(&raw mut val)),
                OperatorBase_9d40::op_deref(elem as *mut OperatorBase_9d40),
            );
        }
        StatusOr_66a2::ctor_30cd(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_bba2,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_1318,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext_9154::status(&raw mut status_value, ctx as *const TraversalContext_9154);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr_bba2::ctor_const_Status_0(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext_9154::IsResourceExhausted(ctx as *const TraversalContext_9154) {
            if ContainerOfImplBase_3040::min_size(this as *const ContainerOfImplBase_3040) > 0 {
                TraversalContext_9154::FailWithBudgetExceeded(ctx as *mut TraversalContext_9154);
                {
                    rt::temp!(t_1, Status);
                    TraversalContext_9154::status(t_1.p(), ctx as *const TraversalContext_9154);
                    StatusOr_bba2::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            {
                rt::temp!(t_2, list_98dd);
                list_98dd::ctor(t_2.p());
                StatusOr_bba2::ctor_f69f(ret, t_2.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_7ca1);
            DomainBase_d883::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_d883, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_7ca1::to_bool(&raw const seed) {
                StatusOr_bba2::ctor_f69f(ret, optional_7ca1::__Cr_op_deref_30e9a(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase_3040::ChooseRandomInitialSize(this as *mut ContainerOfImplBase_3040, prng);
        let mut val = rt::room!(list_98dd);
        list_98dd::ctor(&raw mut val);
        let _val = rt::guard(&raw mut val);
        while list_98dd::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr_00e4);
            DomainBase_1a5a::InitWithTraversalCtx(
                &raw mut elem,
                &raw mut (*this).base.inner_.base,
                prng,
                &mut rt::scoped(InitTraversalContext_2682::new_b484(ctx)).0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr_00e4::ok(&raw const elem) {
                if list_98dd::size(&raw const val)
                    >= ContainerOfImplBase_3040::min_size(this as *const ContainerOfImplBase_3040)
                {
                    StatusOr_bba2::ctor_f69f(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t_3, Status);
                    StatusOr_00e4::status(t_3.p(), &raw mut elem);
                    StatusOr_bba2::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            list_98dd::insert(
                &raw mut val,
                __list_const_iterator_f3ad::new(list_98dd::end(&raw mut val)),
                OperatorBase_70f3::op_deref(&raw mut elem as *mut OperatorBase_70f3),
            );
        }
        StatusOr_bba2::ctor_f69f(ret, &raw mut val);
    }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut string) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(string::begin(val).__i_, string::end(val).__i_) {
            total_weight = total_weight.wrapping_add(DomainBase_ArbitraryImpl_i8_i8::CountNumberOfFields(
                &raw mut (*this).base.inner_.base,
                i,
            ));
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut string) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(string::begin(val).__i_, string::end(val).__i_) {
            total_weight = total_weight
                .wrapping_add(DomainBase_InRangeImpl_i8_i8::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_CopyableAny) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(Domain_Value::CountNumberOfFields(&raw mut (*this).base.inner_, i));
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut vector_i32) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(vector_i32::begin(val).__i_, vector_i32::end(val).__i_) {
            total_weight = total_weight.wrapping_add(DomainBase_InRangeImpl_i32_i32::CountNumberOfFields(
                &raw mut (*this).base.inner_.base,
                i,
            ));
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut vector_u8) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(vector_u8::begin(val).__i_, vector_u8::end(val).__i_) {
            total_weight = total_weight.wrapping_add(DomainBase_ArbitraryImpl_u8_u8::CountNumberOfFields(
                &raw mut (*this).base.inner_.base,
                i,
            ));
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_tuple_i8) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_tuple_i8::begin(val);
        let end_1 = list_tuple_i8::end(val);
        while op_ne___list_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let i: *mut tuple_i8 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_97b8::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_ff33) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_ff33::begin(val);
        let end_1 = list_ff33::end(val);
        while op_ne(begin_1, end_1) {
            let i: *mut tuple_e895 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_8c62::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_0a15::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut __Cr_vector_u16_afb8d) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(__Cr_vector_u16_afb8d::begin(val).__i_, __Cr_vector_u16_afb8d::end(val).__i_) {
            total_weight = total_weight.wrapping_add(DomainBase_ArbitraryImpl_u16_u16::CountNumberOfFields(
                &raw mut (*this).base.inner_.base,
                i,
            ));
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_tuple_i8) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_tuple_i8::begin(val);
        let end_1 = list_tuple_i8::end(val);
        while op_ne___list_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let i: *mut tuple_i8 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_2aef::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_ff33) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_ff33::begin(val);
        let end_1 = list_ff33::end(val);
        while op_ne(begin_1, end_1) {
            let i: *mut tuple_e895 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_7676::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_0a15::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_tuple_ElementOfImplCorpusType_u8) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin(val);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end(val);
        while op_ne___list_iterator_199d_ref(begin_1, end_1) {
            let i: *mut tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_cc43::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_199d::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_tuple_u8_ElementOfImplCorpusType) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin(val);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end(val);
        while op_ne___list_iterator_c9d6_ref(begin_1, end_1) {
            let i: *mut tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_c587::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_c9d6::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_6dd3) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_6dd3::begin(val);
        let end_1 = list_6dd3::end(val);
        while op_ne___list_iterator_cbf7_ref(begin_1, end_1) {
            let i: *mut tuple_5bd2 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_1172::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_cbf7::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_db77) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_db77::begin(val);
        let end_1 = list_db77::end(val);
        while op_ne___list_iterator_e52d_ref(begin_1, end_1) {
            let i: *mut tuple_59c5 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_1f4d::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_e52d::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_ElementOfImplCorpusType) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_ElementOfImplCorpusType::begin(val);
        let end_1 = list_ElementOfImplCorpusType::end(val);
        while op_ne___list_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            let i: *mut ElementOfImplCorpusType = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_9756::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_CopyableAny) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(Domain_FuzzBinopOp::CountNumberOfFields(&raw mut (*this).base.inner_, i));
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_c801) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_c801::begin(val);
        let end_1 = list_c801::end(val);
        while op_ne___list_iterator_47e2_ref(begin_1, end_1) {
            let i: *mut tuple_f893 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_7e63::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_47e2::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_CopyableAny) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(Domain_Module::CountNumberOfFields(&raw mut (*this).base.inner_, i));
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_24c3) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_24c3::begin(val);
        let end_1 = list_24c3::end(val);
        while op_ne___list_iterator_f661_ref(begin_1, end_1) {
            let i: *mut variant_37e9 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_9140::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_f661::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_c7b7) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_c7b7::begin(val);
        let end_1 = list_c7b7::end(val);
        while op_ne___list_iterator_8479_ref(begin_1, end_1) {
            let i: *mut tuple_d73d = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_0266::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_8479::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, val: *mut list_98dd) -> usize {
        let mut total_weight: usize = 0;
        let mut begin_1 = list_98dd::begin(val);
        let end_1 = list_98dd::end(val);
        while op_ne___list_iterator_2401_ref(begin_1, end_1) {
            let i: *mut tuple_8365 = begin_1.op_deref();
            total_weight =
                total_weight.wrapping_add(DomainBase_1a5a::CountNumberOfFields(&raw mut (*this).base.inner_.base, i));
            __list_iterator_2401::op_inc(&raw mut begin_1);
        }
        total_weight
    }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(string::begin(val).__i_, string::end(val).__i_) {
            field_counter = field_counter.wrapping_add(DomainBase_ArbitraryImpl_i8_i8::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(string::begin(val).__i_, string::end(val).__i_) {
            field_counter = field_counter.wrapping_add(DomainBase_InRangeImpl_i8_i8::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(Domain_Value::MutateSelectedField(
                &raw mut (*this).base.inner_,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut vector_i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(vector_i32::begin(val).__i_, vector_i32::end(val).__i_) {
            field_counter = field_counter.wrapping_add(DomainBase_InRangeImpl_i32_i32::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut vector_u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(vector_u8::begin(val).__i_, vector_u8::end(val).__i_) {
            field_counter = field_counter.wrapping_add(DomainBase_ArbitraryImpl_u8_u8::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_tuple_i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_tuple_i8::begin(val);
        let end_1 = list_tuple_i8::end(val);
        while op_ne___list_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let i: *mut tuple_i8 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_97b8::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_ff33,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_ff33::begin(val);
        let end_1 = list_ff33::end(val);
        while op_ne(begin_1, end_1) {
            let i: *mut tuple_e895 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_8c62::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_0a15::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut __Cr_vector_u16_afb8d,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(__Cr_vector_u16_afb8d::begin(val).__i_, __Cr_vector_u16_afb8d::end(val).__i_) {
            field_counter = field_counter.wrapping_add(DomainBase_ArbitraryImpl_u16_u16::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_tuple_i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_tuple_i8::begin(val);
        let end_1 = list_tuple_i8::end(val);
        while op_ne___list_iterator_tuple_i8_void_ptr_ref(begin_1, end_1) {
            let i: *mut tuple_i8 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_2aef::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_tuple_i8_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_ff33,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_ff33::begin(val);
        let end_1 = list_ff33::end(val);
        while op_ne(begin_1, end_1) {
            let i: *mut tuple_e895 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_7676::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_0a15::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_tuple_ElementOfImplCorpusType_u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_tuple_ElementOfImplCorpusType_u8::begin(val);
        let end_1 = list_tuple_ElementOfImplCorpusType_u8::end(val);
        while op_ne___list_iterator_199d_ref(begin_1, end_1) {
            let i: *mut tuple_ElementOfImplCorpusType_u8 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_cc43::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_199d::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_tuple_u8_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_tuple_u8_ElementOfImplCorpusType::begin(val);
        let end_1 = list_tuple_u8_ElementOfImplCorpusType::end(val);
        while op_ne___list_iterator_c9d6_ref(begin_1, end_1) {
            let i: *mut tuple_u8_ElementOfImplCorpusType = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_c587::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_c9d6::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_6dd3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_6dd3::begin(val);
        let end_1 = list_6dd3::end(val);
        while op_ne___list_iterator_cbf7_ref(begin_1, end_1) {
            let i: *mut tuple_5bd2 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_1172::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_cbf7::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_db77,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_db77::begin(val);
        let end_1 = list_db77::end(val);
        while op_ne___list_iterator_e52d_ref(begin_1, end_1) {
            let i: *mut tuple_59c5 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_1f4d::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_e52d::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_ElementOfImplCorpusType::begin(val);
        let end_1 = list_ElementOfImplCorpusType::end(val);
        while op_ne___list_iterator_ElementOfImplCorpusType_void_ptr_ref(begin_1, end_1) {
            let i: *mut ElementOfImplCorpusType = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_9756::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_ElementOfImplCorpusType_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(Domain_FuzzBinopOp::MutateSelectedField(
                &raw mut (*this).base.inner_,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_c801,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_c801::begin(val);
        let end_1 = list_c801::end(val);
        while op_ne___list_iterator_47e2_ref(begin_1, end_1) {
            let i: *mut tuple_f893 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_7e63::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_47e2::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_CopyableAny::begin(val);
        let end_1 = list_CopyableAny::end(val);
        while op_ne___list_iterator_CopyableAny_void_ptr_ref(begin_1, end_1) {
            let i: *mut CopyableAny = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(Domain_Module::MutateSelectedField(
                &raw mut (*this).base.inner_,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_CopyableAny_void_ptr::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_24c3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_24c3::begin(val);
        let end_1 = list_24c3::end(val);
        while op_ne___list_iterator_f661_ref(begin_1, end_1) {
            let i: *mut variant_37e9 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_9140::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_f661::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_c7b7,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_c7b7::begin(val);
        let end_1 = list_c7b7::end(val);
        while op_ne___list_iterator_8479_ref(begin_1, end_1) {
            let i: *mut tuple_d73d = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_0266::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_8479::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        val: *mut list_98dd,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin_1 = list_98dd::begin(val);
        let end_1 = list_98dd::end(val);
        while op_ne___list_iterator_2401_ref(begin_1, end_1) {
            let i: *mut tuple_8365 = begin_1.op_deref();
            field_counter = field_counter.wrapping_add(DomainBase_1a5a::MutateSelectedField(
                &raw mut (*this).base.inner_.base,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator_2401::op_inc(&raw mut begin_1);
        }
        field_counter
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_CopyableAny, prng: BitGenRef) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert(
                val,
                __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                    val,
                    include_end::kYes,
                    prng,
                )),
                {
                    Domain_Value::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_tuple_i8, prng: BitGenRef) {
        list_tuple_i8::insert(
            val,
            __list_const_iterator_tuple_i8_void_ptr::new(ChoosePosition_list_tuple_i8(val, include_end::kYes, prng)),
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_ff33, prng: BitGenRef) {
        list_ff33::insert(
            val,
            __list_const_iterator_c0c8::new(ChoosePosition_7d40(val, include_end::kYes, prng)),
            &mut MapImpl_Lambda_06ff::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_tuple_i8, prng: BitGenRef) {
        list_tuple_i8::insert(
            val,
            __list_const_iterator_tuple_i8_void_ptr::new(ChoosePosition_list_tuple_i8(val, include_end::kYes, prng)),
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_ff33, prng: BitGenRef) {
        list_ff33::insert(
            val,
            __list_const_iterator_c0c8::new(ChoosePosition_7d40(val, include_end::kYes, prng)),
            &mut MapImpl_Lambda_3ac6::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_tuple_ElementOfImplCorpusType_u8, prng: BitGenRef) {
        list_tuple_ElementOfImplCorpusType_u8::insert(
            val,
            __list_const_iterator_23ee::new(ChoosePosition_d39e(val, include_end::kYes, prng)),
            &mut AggregateOfImpl_DriverActionSpec_3f17::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_tuple_u8_ElementOfImplCorpusType, prng: BitGenRef) {
        list_tuple_u8_ElementOfImplCorpusType::insert(
            val,
            __list_const_iterator_d148::new(ChoosePosition_6088(val, include_end::kYes, prng)),
            &mut AggregateOfImpl_EdgeSpec_1_4dbe::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_6dd3, prng: BitGenRef) {
        {
            rt::temp!(t_1, tuple_5bd2);
            list_6dd3::insert(
                val,
                __list_const_iterator_1e47::new(ChoosePosition_87cf(val, include_end::kYes, prng)),
                {
                    AggregateOfImpl_SourceModuleSpec_d111::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_db77, prng: BitGenRef) {
        list_db77::insert(
            val,
            __list_const_iterator_c263::new(ChoosePosition_08ee(val, include_end::kYes, prng)),
            &mut AggregateOfImpl_StmtSpec_1_041e::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_ElementOfImplCorpusType, prng: BitGenRef) {
        list_ElementOfImplCorpusType::insert(
            val,
            __list_const_iterator_ElementOfImplCorpusType_void_ptr::new(ChoosePosition_list_ElementOfImplCorpusType(
                val,
                include_end::kYes,
                prng,
            )),
            &mut ElementOfImpl_SyntheticModuleKind::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_CopyableAny, prng: BitGenRef) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert(
                val,
                __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                    val,
                    include_end::kYes,
                    prng,
                )),
                {
                    Domain_FuzzBinopOp::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_c801, prng: BitGenRef) {
        list_c801::insert(
            val,
            __list_const_iterator_efa4::new(ChoosePosition_b853(val, include_end::kYes, prng)),
            &mut AggregateOfImpl_FieldType_1_661c::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_CopyableAny, prng: BitGenRef) {
        {
            rt::temp!(t_1, CopyableAny);
            list_CopyableAny::insert(
                val,
                __list_const_iterator_CopyableAny_void_ptr::new(ChoosePosition_list_CopyableAny(
                    val,
                    include_end::kYes,
                    prng,
                )),
                {
                    Domain_Module::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_24c3, prng: BitGenRef) {
        {
            rt::temp!(t_1, variant_37e9);
            list_24c3::insert(
                val,
                __list_const_iterator_5fba::new(ChoosePosition_aa1b(val, include_end::kYes, prng)),
                {
                    OneOfImpl_8399::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_c7b7, prng: BitGenRef) {
        {
            rt::large_temp!(t_1, tuple_d73d);
            list_c7b7::insert(
                val,
                __list_const_iterator_f75f::new(ChoosePosition_50f8(val, include_end::kYes, prng)),
                {
                    MapImpl_Lambda_4042::Init(t_1.p(), &raw mut (*this).base.inner_, prng);
                    t_1.live()
                },
            )
        };
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn GrowOne(this: *mut Self, val: *mut list_98dd, prng: BitGenRef) {
        list_98dd::insert(
            val,
            __list_const_iterator_f3ad::new(ChoosePosition_d1da(val, include_end::kYes, prng)),
            &mut MapImpl_Lambda_5faa::Init(&raw mut (*this).base.inner_, prng),
        );
    }
}

impl SequenceContainerOfImplBase_727b {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter_i8_ptr,
    ) {
        ArbitraryImpl_i8::Mutate(
            &raw mut (*this).base.inner_,
            it.__Cr_op_deref_const_31ed8(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_3606 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter_i8_ptr,
    ) {
        InRangeImpl_i8::Mutate(
            &raw mut (*this).base.inner_,
            it.__Cr_op_deref_const_31ed8(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_b9c3 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_CopyableAny_void_ptr,
    ) {
        Domain_Value::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_4cf3 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut vector_i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter_i32_ptr,
    ) {
        InRangeImpl_i32::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_d233 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut vector_u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter_u8_ptr,
    ) {
        ArbitraryImpl_u8::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_03ff {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_tuple_i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_tuple_i8_void_ptr,
    ) {
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_83d6 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_ff33,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_0a15,
    ) {
        MapImpl_Lambda_06ff::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_311b {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut __Cr_vector_u16_afb8d,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __Cr___wrap_iter_u16_ptr_d44c5,
    ) {
        ArbitraryImpl_u16::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_5552 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_tuple_i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_tuple_i8_void_ptr,
    ) {
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_4f32 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_ff33,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_0a15,
    ) {
        MapImpl_Lambda_3ac6::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_9174 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_tuple_ElementOfImplCorpusType_u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_199d,
    ) {
        AggregateOfImpl_DriverActionSpec_3f17::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_4045 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_tuple_u8_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_c9d6,
    ) {
        AggregateOfImpl_EdgeSpec_1_4dbe::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_8cc0 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_6dd3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_cbf7,
    ) {
        AggregateOfImpl_SourceModuleSpec_d111::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_3e66 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_db77,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_e52d,
    ) {
        AggregateOfImpl_StmtSpec_1_041e::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_af01 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_ElementOfImplCorpusType_void_ptr,
    ) {
        ElementOfImpl_SyntheticModuleKind::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_9b5e {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_CopyableAny_void_ptr,
    ) {
        Domain_FuzzBinopOp::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_b436 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_c801,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_47e2,
    ) {
        AggregateOfImpl_FieldType_1_661c::Mutate(
            &raw mut (*this).base.inner_,
            it.op_deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBase_a286 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_CopyableAny_void_ptr,
    ) {
        Domain_Module::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_8242 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_24c3,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_f661,
    ) {
        OneOfImpl_8399::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_a70e {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_c7b7,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_8479,
    ) {
        MapImpl_Lambda_4042::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBase_f4b8 {
    #[inline]
    pub unsafe fn MutateElement(
        this: *mut Self,
        p1: *mut list_98dd,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator_2401,
    ) {
        MapImpl_Lambda_5faa::Mutate(&raw mut (*this).base.inner_, it.op_deref(), prng, metadata, only_shrink);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_string_ArbitraryImpl_i8 {
    pub base: SequenceContainerOfImplBase_727b,
}

impl SequenceContainerOfImpl_string_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SequenceContainerOfImplBase_727b::ctor(this as *mut SequenceContainerOfImplBase_727b);
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_a79db(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_727b::internal_ctor_SequenceContainerOfImplBase_727b_ref_f4554(
            this as *mut SequenceContainerOfImplBase_727b,
            p1 as *const SequenceContainerOfImplBase_727b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_3ed1b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_727b::internal_ctor_SequenceContainerOfImplBase_727b_ref_89092(
            this as *mut SequenceContainerOfImplBase_727b,
            p1 as *mut SequenceContainerOfImplBase_727b,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_727b::dtor(this as *mut SequenceContainerOfImplBase_727b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_string_InRangeImpl_i8 {
    pub base: SequenceContainerOfImplBase_3606,
}

impl rt::Destroy for SequenceContainerOfImpl_string_InRangeImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_string_InRangeImpl_i8) {
        SequenceContainerOfImpl_string_InRangeImpl_i8::dtor(this)
    }
}

impl SequenceContainerOfImpl_string_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_50df9(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_3606::internal_ctor_SequenceContainerOfImplBase_3606_ref_47cbe(
            this as *mut SequenceContainerOfImplBase_3606,
            p1 as *const SequenceContainerOfImplBase_3606,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_3606::internal_ctor_SequenceContainerOfImplBase_3606_ref_670b6(
            this as *mut SequenceContainerOfImplBase_3606,
            p1 as *mut SequenceContainerOfImplBase_3606,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut InRangeImpl_i8) {
        SequenceContainerOfImplBase_3606::ctor(this as *mut SequenceContainerOfImplBase_3606, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_3606::dtor(this as *mut SequenceContainerOfImplBase_3606);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_Value_Domain_Value {
    pub base: SequenceContainerOfImplBase_b9c3,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_Value_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_Value_Domain_Value) {
        SequenceContainerOfImpl_vector_Value_Domain_Value::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_Value_Domain_Value {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_bce2b(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_b9c3::internal_ctor_SequenceContainerOfImplBase_b9c3_ref_af810(
            this as *mut SequenceContainerOfImplBase_b9c3,
            p1 as *const SequenceContainerOfImplBase_b9c3,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Value_Domain_Val_d6f69(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_b9c3::internal_ctor_SequenceContainerOfImplBase_b9c3_ref_974d0(
            this as *mut SequenceContainerOfImplBase_b9c3,
            p1 as *mut SequenceContainerOfImplBase_b9c3,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Domain_Value) {
        SequenceContainerOfImplBase_b9c3::ctor(this as *mut SequenceContainerOfImplBase_b9c3, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_b9c3::dtor(this as *mut SequenceContainerOfImplBase_b9c3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
    pub base: SequenceContainerOfImplBase_4cf3,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32) {
        SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_i32_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__4156d(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_4cf3::internal_ctor_SequenceContainerOfImplBase_4cf3_ref_80aff(
            this as *mut SequenceContainerOfImplBase_4cf3,
            p1 as *const SequenceContainerOfImplBase_4cf3,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__777b6(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4cf3::internal_ctor_SequenceContainerOfImplBase_4cf3_ref_28e05(
            this as *mut SequenceContainerOfImplBase_4cf3,
            p1 as *mut SequenceContainerOfImplBase_4cf3,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut InRangeImpl_i32) {
        SequenceContainerOfImplBase_4cf3::ctor(this as *mut SequenceContainerOfImplBase_4cf3, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_4cf3::dtor(this as *mut SequenceContainerOfImplBase_4cf3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
    pub base: SequenceContainerOfImplBase_d233,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8) {
        SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_f0125(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_d233::internal_ctor_SequenceContainerOfImplBase_d233_ref_83ae6(
            this as *mut SequenceContainerOfImplBase_d233,
            p1 as *const SequenceContainerOfImplBase_d233,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_d233::internal_ctor_SequenceContainerOfImplBase_d233_ref_1c039(
            this as *mut SequenceContainerOfImplBase_d233,
            p1 as *mut SequenceContainerOfImplBase_d233,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut ArbitraryImpl_u8) {
        SequenceContainerOfImplBase_d233::ctor(this as *mut SequenceContainerOfImplBase_d233, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_d233::dtor(this as *mut SequenceContainerOfImplBase_d233);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u8_7bbb {
    pub base: SequenceContainerOfImplBase_03ff,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_7bbb {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_7bbb) {
        SequenceContainerOfImpl_vector_u8_7bbb::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_7bbb {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_3bdf6(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_03ff::internal_ctor_SequenceContainerOfImplBase_03ff_ref_6ad78(
            this as *mut SequenceContainerOfImplBase_03ff,
            p1 as *const SequenceContainerOfImplBase_03ff,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_7bbb_ref_2ded2(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_03ff::internal_ctor_SequenceContainerOfImplBase_03ff_ref_f0a3a(
            this as *mut SequenceContainerOfImplBase_03ff,
            p1 as *mut SequenceContainerOfImplBase_03ff,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67) {
        SequenceContainerOfImplBase_03ff::ctor(this as *mut SequenceContainerOfImplBase_03ff, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_03ff::dtor(this as *mut SequenceContainerOfImplBase_03ff);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u8_8317 {
    pub base: SequenceContainerOfImplBase_83d6,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u8_8317 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u8_8317) {
        SequenceContainerOfImpl_vector_u8_8317::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u8_8317 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_21685(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_83d6::internal_ctor_SequenceContainerOfImplBase_83d6_ref_d51ff(
            this as *mut SequenceContainerOfImplBase_83d6,
            p1 as *const SequenceContainerOfImplBase_83d6,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u8_8317_ref_f304c(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_83d6::internal_ctor_SequenceContainerOfImplBase_83d6_ref_eb819(
            this as *mut SequenceContainerOfImplBase_83d6,
            p1 as *mut SequenceContainerOfImplBase_83d6,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut MapImpl_Lambda_06ff) {
        SequenceContainerOfImplBase_83d6::ctor(this as *mut SequenceContainerOfImplBase_83d6, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_83d6::dtor(this as *mut SequenceContainerOfImplBase_83d6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
    pub base: SequenceContainerOfImplBase_311b,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16) {
        SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_b6304(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_311b::internal_ctor_SequenceContainerOfImplBase_311b_ref_f05f3(
            this as *mut SequenceContainerOfImplBase_311b,
            p1 as *const SequenceContainerOfImplBase_311b,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_ArbitraryImp_7b59b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_311b::internal_ctor_SequenceContainerOfImplBase_311b_ref_b7fbe(
            this as *mut SequenceContainerOfImplBase_311b,
            p1 as *mut SequenceContainerOfImplBase_311b,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut ArbitraryImpl_u16) {
        SequenceContainerOfImplBase_311b::ctor(this as *mut SequenceContainerOfImplBase_311b, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_311b::dtor(this as *mut SequenceContainerOfImplBase_311b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u16_fd77 {
    pub base: SequenceContainerOfImplBase_5552,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_fd77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_fd77) {
        SequenceContainerOfImpl_vector_u16_fd77::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_fd77 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_5e12a(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_5552::internal_ctor_SequenceContainerOfImplBase_5552_ref_917ef(
            this as *mut SequenceContainerOfImplBase_5552,
            p1 as *const SequenceContainerOfImplBase_5552,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fd77_ref_f7284(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_5552::internal_ctor_SequenceContainerOfImplBase_5552_ref_b8b18(
            this as *mut SequenceContainerOfImplBase_5552,
            p1 as *mut SequenceContainerOfImplBase_5552,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510) {
        SequenceContainerOfImplBase_5552::ctor(this as *mut SequenceContainerOfImplBase_5552, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_5552::dtor(this as *mut SequenceContainerOfImplBase_5552);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_u16_fa3a {
    pub base: SequenceContainerOfImplBase_4f32,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_u16_fa3a {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_u16_fa3a) {
        SequenceContainerOfImpl_vector_u16_fa3a::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_u16_fa3a {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_ec5f5(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_4f32::internal_ctor_SequenceContainerOfImplBase_4f32_ref_a323a(
            this as *mut SequenceContainerOfImplBase_4f32,
            p1 as *const SequenceContainerOfImplBase_4f32,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_u16_fa3a_ref_c50e8(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4f32::internal_ctor_SequenceContainerOfImplBase_4f32_ref_d4053(
            this as *mut SequenceContainerOfImplBase_4f32,
            p1 as *mut SequenceContainerOfImplBase_4f32,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut MapImpl_Lambda_3ac6) {
        SequenceContainerOfImplBase_4f32::ctor(this as *mut SequenceContainerOfImplBase_4f32, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_4f32::dtor(this as *mut SequenceContainerOfImplBase_4f32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_cccd {
    pub base: SequenceContainerOfImplBase_9174,
}

impl rt::Destroy for SequenceContainerOfImpl_cccd {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_cccd) { SequenceContainerOfImpl_cccd::dtor(this) }
}

impl SequenceContainerOfImpl_cccd {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_cccd_ref_770d9(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_9174::internal_ctor_SequenceContainerOfImplBase_9174_ref_eb054(
            this as *mut SequenceContainerOfImplBase_9174,
            p1 as *const SequenceContainerOfImplBase_9174,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_cccd_ref_939a1(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_9174::internal_ctor_SequenceContainerOfImplBase_9174_ref_0c331(
            this as *mut SequenceContainerOfImplBase_9174,
            p1 as *mut SequenceContainerOfImplBase_9174,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_DriverActionSpec_3f17(
        this: *mut Self,
        p1: *mut AggregateOfImpl_DriverActionSpec_3f17,
    ) {
        SequenceContainerOfImplBase_9174::ctor_AggregateOfImpl_DriverActionSpec_3f17(
            this as *mut SequenceContainerOfImplBase_9174,
            p1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_9174::dtor(this as *mut SequenceContainerOfImplBase_9174);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
    pub base: SequenceContainerOfImplBase_4045,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_EdgeSpec_0b25) {
        SequenceContainerOfImpl_vector_EdgeSpec_0b25::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_EdgeSpec_0b25 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_143be(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_4045::internal_ctor_SequenceContainerOfImplBase_4045_ref_5f373(
            this as *mut SequenceContainerOfImplBase_4045,
            p1 as *const SequenceContainerOfImplBase_4045,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_971c6(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_4045::internal_ctor_SequenceContainerOfImplBase_4045_ref_5a476(
            this as *mut SequenceContainerOfImplBase_4045,
            p1 as *mut SequenceContainerOfImplBase_4045,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
        SequenceContainerOfImplBase_4045::ctor(this as *mut SequenceContainerOfImplBase_4045, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_4045::dtor(this as *mut SequenceContainerOfImplBase_4045);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_4edc {
    pub base: SequenceContainerOfImplBase_8cc0,
}

impl rt::Destroy for SequenceContainerOfImpl_4edc {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_4edc) { SequenceContainerOfImpl_4edc::dtor(this) }
}

impl SequenceContainerOfImpl_4edc {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_4edc_ref_7dc9f(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_8cc0::internal_ctor_SequenceContainerOfImplBase_8cc0_ref_1c652(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1 as *const SequenceContainerOfImplBase_8cc0,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_4edc_ref_c61fb(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_8cc0::internal_ctor_SequenceContainerOfImplBase_8cc0_ref_6ba17(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1 as *mut SequenceContainerOfImplBase_8cc0,
        );
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_SourceModuleSpec_d111(
        this: *mut Self,
        p1: *mut AggregateOfImpl_SourceModuleSpec_d111,
    ) {
        SequenceContainerOfImplBase_8cc0::ctor_AggregateOfImpl_SourceModuleSpec_d111(
            this as *mut SequenceContainerOfImplBase_8cc0,
            p1,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_8cc0::dtor(this as *mut SequenceContainerOfImplBase_8cc0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_StmtSpec_3667 {
    pub base: SequenceContainerOfImplBase_3e66,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_StmtSpec_3667 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_StmtSpec_3667) {
        SequenceContainerOfImpl_vector_StmtSpec_3667::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_StmtSpec_3667 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_f23d2(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_3e66::internal_ctor_SequenceContainerOfImplBase_3e66_ref_440c3(
            this as *mut SequenceContainerOfImplBase_3e66,
            p1 as *const SequenceContainerOfImplBase_3e66,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_91110(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_3e66::internal_ctor_SequenceContainerOfImplBase_3e66_ref_0a01d(
            this as *mut SequenceContainerOfImplBase_3e66,
            p1 as *mut SequenceContainerOfImplBase_3e66,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut AggregateOfImpl_StmtSpec_1_041e) {
        SequenceContainerOfImplBase_3e66::ctor(this as *mut SequenceContainerOfImplBase_3e66, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_3e66::dtor(this as *mut SequenceContainerOfImplBase_3e66);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_0fef {
    pub base: SequenceContainerOfImplBase_af01,
}

impl rt::Destroy for SequenceContainerOfImpl_0fef {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_0fef) { SequenceContainerOfImpl_0fef::dtor(this) }
}

impl SequenceContainerOfImpl_0fef {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_0fef_ref_58f32(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_af01::internal_ctor_SequenceContainerOfImplBase_af01_ref_3eba1(
            this as *mut SequenceContainerOfImplBase_af01,
            p1 as *const SequenceContainerOfImplBase_af01,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_0fef_ref_9ac2b(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_af01::internal_ctor_SequenceContainerOfImplBase_af01_ref_c37e2(
            this as *mut SequenceContainerOfImplBase_af01,
            p1 as *mut SequenceContainerOfImplBase_af01,
        );
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind(this: *mut Self, p1: *mut ElementOfImpl_SyntheticModuleKind) {
        SequenceContainerOfImplBase_af01::ctor(this as *mut SequenceContainerOfImplBase_af01, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_af01::dtor(this as *mut SequenceContainerOfImplBase_af01);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_a678 {
    pub base: SequenceContainerOfImplBase_9b5e,
}

impl rt::Destroy for SequenceContainerOfImpl_a678 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_a678) { SequenceContainerOfImpl_a678::dtor(this) }
}

impl SequenceContainerOfImpl_a678 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_a678_ref_e4717(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_9b5e::internal_ctor_SequenceContainerOfImplBase_9b5e_ref_5afbe(
            this as *mut SequenceContainerOfImplBase_9b5e,
            p1 as *const SequenceContainerOfImplBase_9b5e,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_a678_ref_67e65(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_9b5e::internal_ctor_SequenceContainerOfImplBase_9b5e_ref_fdfeb(
            this as *mut SequenceContainerOfImplBase_9b5e,
            p1 as *mut SequenceContainerOfImplBase_9b5e,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Domain_FuzzBinopOp) {
        SequenceContainerOfImplBase_9b5e::ctor(this as *mut SequenceContainerOfImplBase_9b5e, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_9b5e::dtor(this as *mut SequenceContainerOfImplBase_9b5e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_FieldType_ad7d {
    pub base: SequenceContainerOfImplBase_b436,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_FieldType_ad7d {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_FieldType_ad7d) {
        SequenceContainerOfImpl_vector_FieldType_ad7d::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_FieldType_ad7d {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_FieldType_ad7d_r_24cf2(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_b436::internal_ctor_SequenceContainerOfImplBase_b436_ref_3facc(
            this as *mut SequenceContainerOfImplBase_b436,
            p1 as *const SequenceContainerOfImplBase_b436,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_FieldType_ad7d_r_af885(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_b436::internal_ctor_SequenceContainerOfImplBase_b436_ref_07d2f(
            this as *mut SequenceContainerOfImplBase_b436,
            p1 as *mut SequenceContainerOfImplBase_b436,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut AggregateOfImpl_FieldType_1_661c) {
        SequenceContainerOfImplBase_b436::ctor(this as *mut SequenceContainerOfImplBase_b436, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_b436::dtor(this as *mut SequenceContainerOfImplBase_b436);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_Module_Domain_Module {
    pub base: SequenceContainerOfImplBase_a286,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_Module_Domain_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_Module_Domain_Module) {
        SequenceContainerOfImpl_vector_Module_Domain_Module::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_Module_Domain_Module {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_f1715(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_a286::internal_ctor_SequenceContainerOfImplBase_a286_ref_62ce6(
            this as *mut SequenceContainerOfImplBase_a286,
            p1 as *const SequenceContainerOfImplBase_a286,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_7a06f(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_a286::internal_ctor_SequenceContainerOfImplBase_a286_ref_00c93(
            this as *mut SequenceContainerOfImplBase_a286,
            p1 as *mut SequenceContainerOfImplBase_a286,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Domain_Module) {
        SequenceContainerOfImplBase_a286::ctor(this as *mut SequenceContainerOfImplBase_a286, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_a286::dtor(this as *mut SequenceContainerOfImplBase_a286);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_6df2 {
    pub base: SequenceContainerOfImplBase_8242,
}

impl rt::Destroy for SequenceContainerOfImpl_6df2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_6df2) { SequenceContainerOfImpl_6df2::dtor(this) }
}

impl SequenceContainerOfImpl_6df2 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_6df2_ref_c6ef4(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplBase_8242::internal_ctor_SequenceContainerOfImplBase_8242_ref_80efc(
            this as *mut SequenceContainerOfImplBase_8242,
            p1 as *const SequenceContainerOfImplBase_8242,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_6df2_ref_e9c87(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_8242::internal_ctor_SequenceContainerOfImplBase_8242_ref_e70e3(
            this as *mut SequenceContainerOfImplBase_8242,
            p1 as *mut SequenceContainerOfImplBase_8242,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut OneOfImpl_8399) {
        SequenceContainerOfImplBase_8242::ctor(this as *mut SequenceContainerOfImplBase_8242, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_8242::dtor(this as *mut SequenceContainerOfImplBase_8242);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_SubType_db79 {
    pub base: SequenceContainerOfImplBase_a70e,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_SubType_db79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_SubType_db79) {
        SequenceContainerOfImpl_vector_SubType_db79::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_SubType_db79 {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_548e4(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_a70e::internal_ctor_SequenceContainerOfImplBase_a70e_ref_6078f(
            this as *mut SequenceContainerOfImplBase_a70e,
            p1 as *const SequenceContainerOfImplBase_a70e,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_SubType_db79_ref_2f364(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_a70e::internal_ctor_SequenceContainerOfImplBase_a70e_ref_c32ec(
            this as *mut SequenceContainerOfImplBase_a70e,
            p1 as *mut SequenceContainerOfImplBase_a70e,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut MapImpl_Lambda_4042) {
        SequenceContainerOfImplBase_a70e::ctor(this as *mut SequenceContainerOfImplBase_a70e, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_a70e::dtor(this as *mut SequenceContainerOfImplBase_a70e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl_vector_ValType_dc8a {
    pub base: SequenceContainerOfImplBase_f4b8,
}

impl rt::Destroy for SequenceContainerOfImpl_vector_ValType_dc8a {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl_vector_ValType_dc8a) {
        SequenceContainerOfImpl_vector_ValType_dc8a::dtor(this)
    }
}

impl SequenceContainerOfImpl_vector_ValType_dc8a {
    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_47469(
        this: *mut Self,
        p1: *const Self,
    ) {
        SequenceContainerOfImplBase_f4b8::internal_ctor_SequenceContainerOfImplBase_f4b8_ref_212cc(
            this as *mut SequenceContainerOfImplBase_f4b8,
            p1 as *const SequenceContainerOfImplBase_f4b8,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_SequenceContainerOfImpl_vector_ValType_dc8a_ref_37cd0(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBase_f4b8::internal_ctor_SequenceContainerOfImplBase_f4b8_ref_bd1d4(
            this as *mut SequenceContainerOfImplBase_f4b8,
            p1 as *mut SequenceContainerOfImplBase_f4b8,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut MapImpl_Lambda_5faa) {
        SequenceContainerOfImplBase_f4b8::ctor(this as *mut SequenceContainerOfImplBase_f4b8, p1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImplBase_f4b8::dtor(this as *mut SequenceContainerOfImplBase_f4b8);
    }
}
