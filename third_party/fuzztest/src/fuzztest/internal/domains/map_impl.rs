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
// From third_party/fuzztest/src/fuzztest/internal/domains/map_impl.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::tuple::{
    get_0_bool, get_0_bool_1094, get_0_i32, get_0_i32_1094, get_0_u32, get_0_u32_1094, tuple_bool, tuple_i32, tuple_u32,
};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__functional::invoke::{
    invoke_Lambda_ref_Float32_ref, invoke_Lambda_ref_Simd128_ref,
};
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_storage_base_array_i32_4, __optional_storage_base_tuple_array_i32_4, optional_2562, optional_5011,
    optional_581d, optional_720b, optional_a48c, optional_array_i32_4, optional_dc40, optional_f4fa,
    optional_tuple_CopyableAny, optional_tuple_array_i32_4, optional_tuple_bool, optional_tuple_f64,
    optional_tuple_i32, optional_tuple_i32_i32_tuple_i32, optional_tuple_i8, optional_tuple_list_CopyableAny,
    optional_tuple_string, optional_tuple_u32, optional_tuple_variant_Flag_Flag,
};
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_10, integral_constant_usize_11, integral_constant_usize_12, integral_constant_usize_5,
    integral_constant_usize_6, integral_constant_usize_7, integral_constant_usize_8, integral_constant_usize_9,
};
use crate::test_::unittests::copies::lib::__vector::vector::__Cr_vector_Value_e452e;
use crate::test_::unittests::copies::lib::list::{list_CopyableAny, list_tuple_string_CopyableAny};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_InRangeImpl_i32_ref_Lambda_ref_tuple_InRangeImpl_i32_ref_1370_90d58,
    __Cr_apply_Lambda_tuple_InRangeImpl_i8_ref_Lambda_ref_tuple_InRangeImpl_i8_ref_1370_11175,
    __Cr_apply_Lambda_tuple_InRangeImpl_i8_ref_Lambda_ref_tuple_InRangeImpl_i8_ref_1370_1f79a, apply_Lambda_046c,
    apply_Lambda_375b, apply_Lambda_518c, apply_Lambda_54e5, apply_Lambda_777a, apply_Lambda_79a1, apply_Lambda_8563,
    apply_Lambda_908b, apply_Lambda_9472, apply_Lambda_9bf6, apply_Lambda_a112, apply_Lambda_ae9c, apply_Lambda_b2a3,
    apply_Lambda_d59f, apply_Lambda_dc5b, apply_Lambda_e49a, apply_Lambda_tuple_Domain_Value_ref, get_0_02e6,
    get_0_0bdb, get_0_1319, get_0_28c0, get_0_2b3d, get_0_3260, get_0_3473, get_0_41bb, get_0_4475, get_0_59d6,
    get_0_5cb5, get_0_67d7, get_0_70ce, get_0_7208, get_0_7aeb, get_0_7dbe, get_0_844e, get_0_9b73,
    get_0_ArbitraryImpl_bool, get_0_ArbitraryImpl_bool_1094, get_0_ArbitraryImpl_f64, get_0_ArbitraryImpl_f64_1094,
    get_0_ArbitraryImpl_string, get_0_ArbitraryImpl_string_1094, get_0_ArbitraryImpl_u32, get_0_ArbitraryImpl_u32_1094,
    get_0_CopyableAny, get_0_CopyableAny_1094, get_0_Domain_Value, get_0_Domain_Value_1094, get_0_InRangeImpl_i32,
    get_0_InRangeImpl_i32_1094, get_0_InRangeImpl_i8, get_0_InRangeImpl_i8_1094, get_0_a029, get_0_a250, get_0_abab,
    get_0_array_i32_4, get_0_array_i32_4_1094, get_0_b6b8, get_0_c0c3, get_0_c635, get_0_d9c5, get_0_daad, get_0_db84,
    get_0_dbcb, get_0_e12d, get_0_e134, get_0_e3d8, get_0_f64, get_0_f64_1094, get_0_fc86, get_0_i32_i32_tuple_i32,
    get_0_i32_i32_tuple_i32_1094, get_0_i8, get_0_i8_1094, get_0_list_CopyableAny, get_0_list_CopyableAny_1094,
    get_0_list_tuple_string_CopyableAny, get_0_list_tuple_string_CopyableAny_1094, get_0_optional_array_i32_4,
    get_0_optional_u32, get_0_string, get_0_string_1094, get_0_tuple_ElementOfImplCorpusType,
    get_0_tuple_ElementOfImplCorpusType_1094, get_0_variant_Flag_Flag, get_0_variant_Flag_Flag_1094, get_10_8198,
    get_10_8879, get_10_b0ac, get_10_d1a0, get_11_4729, get_11_4c07, get_11_9edb, get_11_b5d8, get_12_0558,
    get_12_6053, get_12_8061, get_12_f33a, get_1_38fe, get_1_5fd1, get_1_6275, get_1_698f, get_1_7298, get_1_827e,
    get_1_8e83, get_1_9dfb, get_1_a8ed, get_1_ab47, get_1_e8c6, get_1_efae, get_1_f527, get_1_fd32,
    get_1_i32_i32_tuple_i32, get_1_i32_i32_tuple_i32_1094, get_2_025d, get_2_3947, get_2_477f, get_2_6d11, get_2_6ddf,
    get_2_7c2a, get_2_8a2d, get_2_9c2a, get_2_a0d0, get_2_a49b, get_2_ae75, get_2_b0b8, get_2_ba36, get_2_fa6f,
    get_2_i32_i32_tuple_i32, get_2_i32_i32_tuple_i32_1094, get_3_1b65, get_3_1d8a, get_3_5b7e, get_3_b773, get_4_178a,
    get_4_3452, get_4_45c5, get_4_c576, get_5_8fcf, get_5_c81b, get_5_c932, get_5_cf17, get_6_07f0, get_6_d5c4,
    get_6_da95, get_6_fbc9, get_7_b030, get_7_dab4, get_7_e085, get_7_f802, get_8_2551, get_8_62d7, get_8_8028,
    get_8_8c27, get_9_2301, get_9_2ea2, get_9_c19e, get_9_c320, tuple_0e87, tuple_1b51, tuple_471e, tuple_6925,
    tuple_774c, tuple_7caf, tuple_8365, tuple_993b, tuple_9af5, tuple_ArbitraryImpl_bool, tuple_ArbitraryImpl_f64,
    tuple_ArbitraryImpl_string, tuple_ArbitraryImpl_u32, tuple_CopyableAny, tuple_Domain_Value, tuple_InRangeImpl_i32,
    tuple_InRangeImpl_i32_64c0, tuple_InRangeImpl_i8, tuple_aa9f, tuple_array_i32_4, tuple_cefd, tuple_d73d,
    tuple_dfb1, tuple_e895, tuple_f5b0, tuple_f64, tuple_i32_i32_tuple_i32, tuple_i8, tuple_list_CopyableAny,
    tuple_list_tuple_string_CopyableAny, tuple_optional_array_i32_4, tuple_optional_u32, tuple_string,
    tuple_tuple_ElementOfImplCorpusType, tuple_variant_Flag_Flag,
};
use crate::test_::unittests::copies::lib::variant::{variant_00fe, variant_FunctionType_a37b};
use crate::test_::unittests::json::json_unittest::{
    ArbitraryJsonPrimitive_bool_Lambda, ArbitraryJsonPrimitive_f64_Lambda, ArbitraryJsonPrimitive_string_Lambda,
};
use crate::test_::unittests::regexp::regexp_fuzzer::{
    ArbitraryBytes_u16_Lambda, ArbitraryBytes_u8_Lambda, ArbitraryFlags_Lambda_54,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32_Lambda_277, ArbitraryFloat32_Lambda_279,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructure_Lambda, ArbitrarySimd_Lambda_651, ArbitrarySimd_Lambda_653, ExtMulPairwiseTree_Lambda,
    FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RefType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOf_FuzzBinopOp_6c6f_Lambda, ConstructorOf_RefType_d3ff_Lambda, ConstructorOf_SubType_ccc0_Lambda,
    ConstructorOf_ValType_789e_Lambda, ConstructorOf_ValType_d1cd_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_array_i32_4_0_8b08,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string, ArbitraryImpl_u32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, ContainerOfImplBase_69ee, ContainerOfImplBase_7ef9,
    ContainerOfImplBase_80f1, SequenceContainerOfImplBase_727b, SequenceContainerOfImplBase_b9c3,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0266, DomainBase_0b2a, DomainBase_1879, DomainBase_1a5a, DomainBase_2914, DomainBase_2aef,
    DomainBase_4325, DomainBase_477f, DomainBase_4eac, DomainBase_6998, DomainBase_7676, DomainBase_8c57,
    DomainBase_8c62, DomainBase_8d27, DomainBase_97b8, DomainBase_9dba, DomainBase_ArbitraryImpl_bool_bool,
    DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_u32_u32, DomainBase_InRangeImpl_i32_i32,
    DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u8_u8, DomainBase_b413, DomainBase_b566, DomainBase_dafb,
    DomainBase_dcb6,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_Nullability, ElementOfImpl_SharedFlag, ElementOfImpl_WasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{
    InRangeImpl_i32, InRangeImpl_i8, InRangeImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_9ab7, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainTuple_2b79, ParseWithDomainTuple_41d1, ParseWithDomainTuple_4208, ParseWithDomainTuple_55a2,
    ParseWithDomainTuple_73e0, ParseWithDomainTuple_78c5, ParseWithDomainTuple_9a57,
    ParseWithDomainTuple_ArbitraryImpl_bool, ParseWithDomainTuple_ArbitraryImpl_f64,
    ParseWithDomainTuple_ArbitraryImpl_string, ParseWithDomainTuple_ArbitraryImpl_u32,
    ParseWithDomainTuple_Domain_Value, ParseWithDomainTuple_InRangeImpl_i32, ParseWithDomainTuple_InRangeImpl_i32_8f61,
    ParseWithDomainTuple_InRangeImpl_i8, ParseWithDomainTuple_d299, ParseWithDomainTuple_ed81,
    ParseWithDomainTuple_fdf6, SerializeWithDomainTuple_02fc, SerializeWithDomainTuple_2e2e,
    SerializeWithDomainTuple_5d71, SerializeWithDomainTuple_684a, SerializeWithDomainTuple_7e3b,
    SerializeWithDomainTuple_7e8f, SerializeWithDomainTuple_8427, SerializeWithDomainTuple_ArbitraryImpl_bool,
    SerializeWithDomainTuple_ArbitraryImpl_f64, SerializeWithDomainTuple_ArbitraryImpl_string,
    SerializeWithDomainTuple_ArbitraryImpl_u32, SerializeWithDomainTuple_Domain_Value,
    SerializeWithDomainTuple_InRangeImpl_i32, SerializeWithDomainTuple_InRangeImpl_i32_70ab,
    SerializeWithDomainTuple_InRangeImpl_i8, SerializeWithDomainTuple_b2cb, SerializeWithDomainTuple_bce0,
    SerializeWithDomainTuple_e702,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_13_Lambda_Lambda_54_198a7, internal_ApplyIndex_13_Lambda_Lambda_54_c56f0,
    internal_ApplyIndex_13_Lambda_Lambda_54_ed0f1, internal_ApplyIndex_1_Lambda_Lambda_54_01247,
    internal_ApplyIndex_1_Lambda_Lambda_54_070fe, internal_ApplyIndex_1_Lambda_Lambda_54_18f9c,
    internal_ApplyIndex_1_Lambda_Lambda_54_1b56d, internal_ApplyIndex_1_Lambda_Lambda_54_1cfb4,
    internal_ApplyIndex_1_Lambda_Lambda_54_245aa, internal_ApplyIndex_1_Lambda_Lambda_54_2772d,
    internal_ApplyIndex_1_Lambda_Lambda_54_2b3eb, internal_ApplyIndex_1_Lambda_Lambda_54_2c454,
    internal_ApplyIndex_1_Lambda_Lambda_54_2deb4, internal_ApplyIndex_1_Lambda_Lambda_54_3195a,
    internal_ApplyIndex_1_Lambda_Lambda_54_349bd, internal_ApplyIndex_1_Lambda_Lambda_54_3c120,
    internal_ApplyIndex_1_Lambda_Lambda_54_3ec85, internal_ApplyIndex_1_Lambda_Lambda_54_44b30,
    internal_ApplyIndex_1_Lambda_Lambda_54_4528b, internal_ApplyIndex_1_Lambda_Lambda_54_4e867,
    internal_ApplyIndex_1_Lambda_Lambda_54_4ef0e, internal_ApplyIndex_1_Lambda_Lambda_54_588df,
    internal_ApplyIndex_1_Lambda_Lambda_54_66281, internal_ApplyIndex_1_Lambda_Lambda_54_6a747,
    internal_ApplyIndex_1_Lambda_Lambda_54_6c6c8, internal_ApplyIndex_1_Lambda_Lambda_54_70a3e,
    internal_ApplyIndex_1_Lambda_Lambda_54_732ce, internal_ApplyIndex_1_Lambda_Lambda_54_7665b,
    internal_ApplyIndex_1_Lambda_Lambda_54_76ab7, internal_ApplyIndex_1_Lambda_Lambda_54_8a593,
    internal_ApplyIndex_1_Lambda_Lambda_54_8c90d, internal_ApplyIndex_1_Lambda_Lambda_54_8c951,
    internal_ApplyIndex_1_Lambda_Lambda_54_8cac0, internal_ApplyIndex_1_Lambda_Lambda_54_95ef2,
    internal_ApplyIndex_1_Lambda_Lambda_54_9a254, internal_ApplyIndex_1_Lambda_Lambda_54_9f804,
    internal_ApplyIndex_1_Lambda_Lambda_54_a4062, internal_ApplyIndex_1_Lambda_Lambda_54_a42b2,
    internal_ApplyIndex_1_Lambda_Lambda_54_a45cd, internal_ApplyIndex_1_Lambda_Lambda_54_aae58,
    internal_ApplyIndex_1_Lambda_Lambda_54_ae99c, internal_ApplyIndex_1_Lambda_Lambda_54_b6eab,
    internal_ApplyIndex_1_Lambda_Lambda_54_c700f, internal_ApplyIndex_1_Lambda_Lambda_54_c7bec,
    internal_ApplyIndex_1_Lambda_Lambda_54_d0e59, internal_ApplyIndex_1_Lambda_Lambda_54_de445,
    internal_ApplyIndex_1_Lambda_Lambda_54_e33e9, internal_ApplyIndex_1_Lambda_Lambda_54_e35a8,
    internal_ApplyIndex_1_Lambda_Lambda_54_f0c5e, internal_ApplyIndex_1_Lambda_Lambda_54_f6282,
    internal_ApplyIndex_1_Lambda_Lambda_54_f8f07, internal_ApplyIndex_1_Lambda_Lambda_54_fd730,
    internal_ApplyIndex_1_Lambda_Lambda_54_ff0af, internal_ApplyIndex_3_Lambda_Lambda_54_0c06b,
    internal_ApplyIndex_3_Lambda_Lambda_54_1e3ef, internal_ApplyIndex_3_Lambda_Lambda_54_28bf5,
    internal_ApplyIndex_3_Lambda_Lambda_54_3a0ca, internal_ApplyIndex_3_Lambda_Lambda_54_5bc41,
    internal_ApplyIndex_3_Lambda_Lambda_54_7b7d7, internal_ApplyIndex_3_Lambda_Lambda_54_bf2cc,
    internal_ApplyIndex_3_Lambda_Lambda_54_c238c, internal_ApplyIndex_3_Lambda_Lambda_54_e294d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    MappedPrinter_Lambda_116f, MappedPrinter_Lambda_1552, MappedPrinter_Lambda_4ce7, MappedPrinter_Lambda_6af3,
    MappedPrinter_Lambda_82ab, MappedPrinter_Lambda_83de, MappedPrinter_Lambda_8b28, MappedPrinter_Lambda_9663,
    MappedPrinter_Lambda_ArbitraryImpl_bool, MappedPrinter_Lambda_ArbitraryImpl_f64,
    MappedPrinter_Lambda_ArbitraryImpl_string, MappedPrinter_Lambda_ArbitraryImpl_u32,
    MappedPrinter_Lambda_InRangeImpl_i32, MappedPrinter_Lambda_a1cf, MappedPrinter_Lambda_c74d,
    MappedPrinter_fn_Domain_Value, MappedPrinter_fn_b300, MappedPrinter_fn_e17f,
    internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec, internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool {
    pub base: DomainBase_2914,
    pub mapper_: ArbitraryJsonPrimitive_bool_Lambda,
    pub inner_: tuple_ArbitraryImpl_bool,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_bool) { MapImpl_Lambda_ArbitraryImpl_bool::dtor(this) }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_bool_ref_3ae06(this: *mut Self, p1: *const Self) {
        DomainBase_2914::ctor(this as *mut DomainBase_2914, p1 as *const DomainBase_2914);
        tuple_ArbitraryImpl_bool::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_bool_ref_32340(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_2914) = DomainBase_2914::new_DomainBase_2914_ref(p1 as *mut DomainBase_2914);
        (*this).inner_ = tuple_ArbitraryImpl_bool::new(&raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_ArbitraryImpl_bool::dtor(&raw mut (*this).inner_);
        DomainBase_2914::dtor(this as *mut DomainBase_2914);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64 {
    pub base: DomainBase_0b2a,
    pub mapper_: ArbitraryJsonPrimitive_f64_Lambda,
    pub inner_: tuple_ArbitraryImpl_f64,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_f64) { MapImpl_Lambda_ArbitraryImpl_f64::dtor(this) }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_f64_ref_5a1ac(this: *mut Self, p1: *const Self) {
        DomainBase_0b2a::ctor(this as *mut DomainBase_0b2a, p1 as *const DomainBase_0b2a);
        tuple_ArbitraryImpl_f64::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_f64_ref_cef40(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_0b2a) = DomainBase_0b2a::new_DomainBase_0b2a_ref(p1 as *mut DomainBase_0b2a);
        (*this).inner_ = tuple_ArbitraryImpl_f64::new(&raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_ArbitraryImpl_f64::dtor(&raw mut (*this).inner_);
        DomainBase_0b2a::dtor(this as *mut DomainBase_0b2a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string {
    pub base: DomainBase_1879,
    pub mapper_: ArbitraryJsonPrimitive_string_Lambda,
    pub inner_: tuple_ArbitraryImpl_string,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_string) {
        MapImpl_Lambda_ArbitraryImpl_string::dtor(this)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_string_ref_5b312(this: *mut Self, p1: *const Self) {
        DomainBase_1879::ctor(this as *mut DomainBase_1879, p1 as *const DomainBase_1879);
        tuple_ArbitraryImpl_string::__Cr_ctor_tuple_ArbitraryImpl_string_ref_765fb(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_string_ref_2ddaa(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1879) = DomainBase_1879::new_DomainBase_1879_ref(p1 as *mut DomainBase_1879);
        tuple_ArbitraryImpl_string::__Cr_ctor_tuple_ArbitraryImpl_string_ref_85015(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_ArbitraryImpl_string::dtor(&raw mut (*this).inner_);
        DomainBase_1879::dtor(this as *mut DomainBase_1879);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679 {
    pub base: DomainBase_8c57,
    pub mapper_: ArbitraryFlags_Lambda_54,
    pub inner_: tuple_993b,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_1679 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_1679) { MapImpl_Lambda_1679::dtor(this) }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_1679_ref_fb030(this: *mut Self, p1: *const Self) {
        DomainBase_8c57::ctor(this as *mut DomainBase_8c57, p1 as *const DomainBase_8c57);
        tuple_993b::__Cr_ctor_tuple_993b_ref_f56b8(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_1679_ref_e77ab(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8c57) = DomainBase_8c57::new_DomainBase_8c57_ref(p1 as *mut DomainBase_8c57);
        tuple_993b::__Cr_ctor_tuple_993b_ref_c441b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_993b::dtor(&raw mut (*this).inner_);
        DomainBase_8c57::dtor(this as *mut DomainBase_8c57);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    pub base: DomainBase_97b8,
    pub mapper_: ArbitraryBytes_u8_Lambda,
    pub inner_: tuple_InRangeImpl_i8,
    pub map_function_name_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    pub base: DomainBase_2aef,
    pub mapper_: ArbitraryBytes_u16_Lambda,
    pub inner_: tuple_InRangeImpl_i8,
    pub map_function_name_: string_view,
}

impl rt::Destroy for internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67) {
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::dtor(this)
    }
}

impl rt::Destroy for internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510) {
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::dtor(this)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_9b115(this: *mut Self, p1: *const Self) {
        DomainBase_97b8::ctor(this as *mut DomainBase_97b8, p1 as *const DomainBase_97b8);
        tuple_InRangeImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ref_6d0bf(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_97b8) = DomainBase_97b8::new_DomainBase_97b8_ref(p1 as *mut DomainBase_97b8);
        tuple_InRangeImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ref_6411f(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_8fd4b(this: *mut Self, p1: *const Self) {
        DomainBase_2aef::ctor(this as *mut DomainBase_2aef, p1 as *const DomainBase_2aef);
        tuple_InRangeImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ref_6d0bf(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_2aef) = DomainBase_2aef::new_DomainBase_2aef_ref(p1 as *mut DomainBase_2aef);
        tuple_InRangeImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ref_6411f(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_InRangeImpl_i8::dtor(&raw mut (*this).inner_);
        DomainBase_97b8::dtor(this as *mut DomainBase_97b8);
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_InRangeImpl_i8::dtor(&raw mut (*this).inner_);
        DomainBase_2aef::dtor(this as *mut DomainBase_2aef);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff {
    pub base: DomainBase_8c62,
    pub mapper_: ArbitraryBytes_u8_Lambda,
    pub inner_: tuple_dfb1,
    pub map_function_name_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6 {
    pub base: DomainBase_7676,
    pub mapper_: ArbitraryBytes_u16_Lambda,
    pub inner_: tuple_dfb1,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_06ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_06ff) { MapImpl_Lambda_06ff::dtor(this) }
}

impl rt::Destroy for MapImpl_Lambda_3ac6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_3ac6) { MapImpl_Lambda_3ac6::dtor(this) }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_06ff_ref_4b329(this: *mut Self, p1: *const Self) {
        DomainBase_8c62::ctor(this as *mut DomainBase_8c62, p1 as *const DomainBase_8c62);
        tuple_dfb1::__Cr_ctor_tuple_dfb1_ref_def31(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_06ff_ref_a0542(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8c62) = DomainBase_8c62::new_DomainBase_8c62_ref(p1 as *mut DomainBase_8c62);
        tuple_dfb1::__Cr_ctor_tuple_dfb1_ref_afc79(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3ac6_ref_d82d2(this: *mut Self, p1: *const Self) {
        DomainBase_7676::ctor(this as *mut DomainBase_7676, p1 as *const DomainBase_7676);
        tuple_dfb1::__Cr_ctor_tuple_dfb1_ref_def31(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_7676) = DomainBase_7676::new_DomainBase_7676_ref(p1 as *mut DomainBase_7676);
        tuple_dfb1::__Cr_ctor_tuple_dfb1_ref_afc79(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_dfb1::dtor(&raw mut (*this).inner_);
        DomainBase_8c62::dtor(this as *mut DomainBase_8c62);
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_dfb1::dtor(&raw mut (*this).inner_);
        DomainBase_7676::dtor(this as *mut DomainBase_7676);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32 {
    pub base: DomainBase_dcb6,
    pub mapper_: ArbitraryBinopStructure_Lambda,
    pub inner_: tuple_InRangeImpl_i32,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_InRangeImpl_i32) { MapImpl_Lambda_InRangeImpl_i32::dtor(this) }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_09e16(this: *mut Self, p1: *const Self) {
        DomainBase_dcb6::ctor(this as *mut DomainBase_dcb6, p1 as *const DomainBase_dcb6);
        tuple_InRangeImpl_i32::__Cr_ctor_tuple_InRangeImpl_i32_ref_0371a(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_48ab3(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_dcb6) = DomainBase_dcb6::new_DomainBase_dcb6_ref(p1 as *mut DomainBase_dcb6);
        tuple_InRangeImpl_i32::__Cr_ctor_tuple_InRangeImpl_i32_ref_25f61(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_InRangeImpl_i32::dtor(&raw mut (*this).inner_);
        DomainBase_dcb6::dtor(this as *mut DomainBase_dcb6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246 {
    pub base: DomainBase_b566,
    pub mapper_: ExtMulPairwiseTree_Lambda,
    pub inner_: tuple_1b51,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_e246 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_e246) { MapImpl_Lambda_e246::dtor(this) }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e246_ref_688f3(this: *mut Self, p1: *const Self) {
        DomainBase_b566::ctor(this as *mut DomainBase_b566, p1 as *const DomainBase_b566);
        tuple_1b51::__Cr_ctor_tuple_1b51_ref_4323e(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e246_ref_afbb1(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b566) = DomainBase_b566::new_DomainBase_b566_ref(p1 as *mut DomainBase_b566);
        tuple_1b51::__Cr_ctor_tuple_1b51_ref_5d9c9(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_1b51::dtor(&raw mut (*this).inner_);
        DomainBase_b566::dtor(this as *mut DomainBase_b566);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c {
    pub base: DomainBase_477f,
    pub mapper_: ConstructorOf_ValType_789e_Lambda,
    pub inner_: tuple_774c,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_e38c {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_e38c) { MapImpl_Lambda_e38c::dtor(this) }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e38c_ref_13540(this: *mut Self, p1: *const Self) {
        DomainBase_477f::ctor(this as *mut DomainBase_477f, p1 as *const DomainBase_477f);
        tuple_774c::__Cr_ctor_tuple_774c_ref_eeadb(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e38c_ref_e4223(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_477f) = DomainBase_477f::new_DomainBase_477f_ref(p1 as *mut DomainBase_477f);
        tuple_774c::__Cr_ctor_tuple_774c_ref_0c25b(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_774c::dtor(&raw mut (*this).inner_);
        DomainBase_477f::dtor(this as *mut DomainBase_477f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_8872 {
    pub base: DomainBase_8d27,
    pub mapper_: ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    pub inner_: tuple_InRangeImpl_i32_64c0,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_8872 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_8872) { MapImpl_Lambda_8872::dtor(this) }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_8872_ref_f2905(this: *mut Self, p1: *const Self) {
        DomainBase_8d27::ctor(this as *mut DomainBase_8d27, p1 as *const DomainBase_8d27);
        tuple_InRangeImpl_i32_64c0::__Cr_ctor_tuple_InRangeImpl_i32_64c0_ref_6de31(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_8872_ref_b2b60(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8d27) = DomainBase_8d27::new_DomainBase_8d27_ref(p1 as *mut DomainBase_8d27);
        tuple_InRangeImpl_i32_64c0::__Cr_ctor_tuple_InRangeImpl_i32_64c0_ref_b7d70(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_InRangeImpl_i32_64c0::dtor(&raw mut (*this).inner_);
        DomainBase_8d27::dtor(this as *mut DomainBase_8d27);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3383 {
    pub base: DomainBase_6998,
    pub mapper_: ConstructorOf_RefType_d3ff_Lambda,
    pub inner_: tuple_f5b0,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_3383 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_3383) { MapImpl_Lambda_3383::dtor(this) }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3383_ref_50ce6(this: *mut Self, p1: *const Self) {
        DomainBase_6998::ctor(this as *mut DomainBase_6998, p1 as *const DomainBase_6998);
        tuple_f5b0::__Cr_ctor_tuple_f5b0_ref_29d81(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3383_ref_4bbec(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_6998) = DomainBase_6998::new_DomainBase_6998_ref(p1 as *mut DomainBase_6998);
        tuple_f5b0::__Cr_ctor_tuple_f5b0_ref_a1a1e(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_f5b0::dtor(&raw mut (*this).inner_);
        DomainBase_6998::dtor(this as *mut DomainBase_6998);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_4042 {
    pub base: DomainBase_0266,
    pub mapper_: ConstructorOf_SubType_ccc0_Lambda,
    pub inner_: tuple_0e87,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_4042 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_4042) { MapImpl_Lambda_4042::dtor(this) }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_4042_ref_ca384(this: *mut Self, p1: *const Self) {
        DomainBase_0266::ctor(this as *mut DomainBase_0266, p1 as *const DomainBase_0266);
        tuple_0e87::__Cr_ctor_tuple_0e87_ref_204fd(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_4042_ref_9cd71(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_0266) = DomainBase_0266::new_DomainBase_0266_ref(p1 as *mut DomainBase_0266);
        tuple_0e87::__Cr_ctor_tuple_0e87_ref_85a35(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_0e87::dtor(&raw mut (*this).inner_);
        DomainBase_0266::dtor(this as *mut DomainBase_0266);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa {
    pub base: DomainBase_1a5a,
    pub mapper_: ConstructorOf_ValType_d1cd_Lambda,
    pub inner_: tuple_9af5,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_Lambda_5faa {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_5faa) { MapImpl_Lambda_5faa::dtor(this) }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_5faa_ref_aae81(this: *mut Self, p1: *const Self) {
        DomainBase_1a5a::ctor(this as *mut DomainBase_1a5a, p1 as *const DomainBase_1a5a);
        tuple_9af5::__Cr_ctor_tuple_9af5_ref_fb33f(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_5faa_ref_79ced(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1a5a) = DomainBase_1a5a::new_DomainBase_1a5a_ref(p1 as *mut DomainBase_1a5a);
        tuple_9af5::__Cr_ctor_tuple_9af5_ref_e6ac2(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_9af5::dtor(&raw mut (*this).inner_);
        DomainBase_1a5a::dtor(this as *mut DomainBase_1a5a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d {
    pub base: DomainBase_9dba,
    pub mapper_: Option<unsafe fn(*mut Value, *const map_string_Value)>,
    pub inner_: tuple_6925,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_fn_9d1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_9d1d) { MapImpl_fn_9d1d::dtor(this) }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_9d1d_ref_7c02c(this: *mut Self, p1: *const Self) {
        DomainBase_9dba::ctor(this as *mut DomainBase_9dba, p1 as *const DomainBase_9dba);
        (*this).mapper_ = (*p1).mapper_;
        tuple_6925::__Cr_ctor_tuple_6925_ref_ae4e2(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_9d1d_ref_9c187(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9dba) = DomainBase_9dba::new_DomainBase_9dba_ref(p1 as *mut DomainBase_9dba);
        (*this).mapper_ = (*p1).mapper_;
        tuple_6925::__Cr_ctor_tuple_6925_ref_15eb2(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_6925::dtor(&raw mut (*this).inner_);
        DomainBase_9dba::dtor(this as *mut DomainBase_9dba);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d {
    pub base: DomainBase_dafb,
    pub mapper_: Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    pub inner_: tuple_aa9f,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_fn_fb3d {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_fb3d) { MapImpl_fn_fb3d::dtor(this) }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_fb3d_ref_d80e3(this: *mut Self, p1: *const Self) {
        DomainBase_dafb::ctor(this as *mut DomainBase_dafb, p1 as *const DomainBase_dafb);
        (*this).mapper_ = (*p1).mapper_;
        tuple_aa9f::__Cr_ctor_tuple_aa9f_ref_b0350(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_fb3d_ref_cf7c1(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_dafb) = DomainBase_dafb::new_DomainBase_dafb_ref(p1 as *mut DomainBase_dafb);
        (*this).mapper_ = (*p1).mapper_;
        tuple_aa9f::__Cr_ctor_tuple_aa9f_ref_949dc(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_aa9f::dtor(&raw mut (*this).inner_);
        DomainBase_dafb::dtor(this as *mut DomainBase_dafb);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value {
    pub base: DomainBase_b413,
    pub mapper_: Option<unsafe fn(*mut string, *const Value)>,
    pub inner_: tuple_Domain_Value,
    pub map_function_name_: string_view,
}

impl rt::Destroy for MapImpl_fn_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_Domain_Value) { MapImpl_fn_Domain_Value::dtor(this) }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_Domain_Value_ref_f8ae6(this: *mut Self, p1: *const Self) {
        DomainBase_b413::ctor(this as *mut DomainBase_b413, p1 as *const DomainBase_b413);
        (*this).mapper_ = (*p1).mapper_;
        tuple_Domain_Value::__Cr_ctor_tuple_Domain_Value_ref_40b83(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_Domain_Value_ref_9bf10(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b413) = DomainBase_b413::new_DomainBase_b413_ref(p1 as *mut DomainBase_b413);
        (*this).mapper_ = (*p1).mapper_;
        tuple_Domain_Value::__Cr_ctor_tuple_Domain_Value_ref_ec561(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_Domain_Value::dtor(&raw mut (*this).inner_);
        DomainBase_b413::dtor(this as *mut DomainBase_b413);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_bool_Lambda,
        inner: *mut ArbitraryImpl_bool,
    ) {
        *(this as *mut DomainBase_2914) = DomainBase_2914::new();
        (*this).inner_ = tuple_ArbitraryImpl_bool::new_ArbitraryImpl_bool_0(inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_f64_Lambda,
        inner: *mut ArbitraryImpl_f64,
    ) {
        *(this as *mut DomainBase_0b2a) = DomainBase_0b2a::new();
        (*this).inner_ = tuple_ArbitraryImpl_f64::new_ArbitraryImpl_f64_0(inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_string_Lambda,
        inner: *mut ArbitraryImpl_string,
    ) {
        *(this as *mut DomainBase_1879) = DomainBase_1879::new();
        tuple_ArbitraryImpl_string::ctor_ArbitraryImpl_string_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, mapper: ArbitraryFlags_Lambda_54, inner: *mut OneOfImpl_9ab7) {
        *(this as *mut DomainBase_8c57) = DomainBase_8c57::new();
        tuple_993b::ctor_3eb3(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, mapper: ArbitraryBytes_u8_Lambda, inner: *mut InRangeImpl_i8) {
        *(this as *mut DomainBase_97b8) = DomainBase_97b8::new();
        tuple_InRangeImpl_i8::ctor_InRangeImpl_i8_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, mapper: ArbitraryBytes_u16_Lambda, inner: *mut InRangeImpl_i8) {
        *(this as *mut DomainBase_2aef) = DomainBase_2aef::new();
        tuple_InRangeImpl_i8::ctor_InRangeImpl_i8_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryBytes_u8_Lambda,
        inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    ) {
        *(this as *mut DomainBase_8c62) = DomainBase_8c62::new();
        tuple_dfb1::ctor_0539(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryBytes_u16_Lambda,
        inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    ) {
        *(this as *mut DomainBase_7676) = DomainBase_7676::new();
        tuple_dfb1::ctor_0539(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, mapper: ArbitraryBinopStructure_Lambda, inner: *mut InRangeImpl_i32) {
        *(this as *mut DomainBase_dcb6) = DomainBase_dcb6::new();
        tuple_InRangeImpl_i32::ctor_InRangeImpl_i32_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ExtMulPairwiseTree_Lambda,
        inner: *mut ElementOfImpl_WasmOpcode,
        inner_3: *mut ElementOfImpl_WasmOpcode,
        inner_4: *mut InRangeImpl_u8,
        inner_5: *mut InRangeImpl_u8,
        inner_6: *mut ElementOfImpl_WasmOpcode,
        inner_7: *mut ElementOfImpl_WasmOpcode,
        inner_8: *mut InRangeImpl_u8,
        inner_9: *mut InRangeImpl_u8,
        inner_10: *mut ElementOfImpl_WasmOpcode,
        inner_11: *mut InRangeImpl_u8,
        inner_12: *mut ArbitraryImpl_bool,
        inner_13: *mut ElementOfImpl_WasmOpcode,
        inner_14: *mut ArbitraryImpl_bool,
    ) {
        *(this as *mut DomainBase_b566) = DomainBase_b566::new();
        tuple_1b51::ctor_4bbd(
            &raw mut (*this).inner_,
            inner,
            inner_3,
            inner_4,
            inner_5,
            inner_6,
            inner_7,
            inner_8,
            inner_9,
            inner_10,
            inner_11,
            inner_12,
            inner_13,
            inner_14,
        );
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn ctor_fn(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut Value, *const map_string_Value)>,
        inner: *mut AssociativeContainerOfImpl_map_string_Value_0029,
    ) {
        *(this as *mut DomainBase_9dba) = DomainBase_9dba::new();
        (*this).mapper_ = mapper;
        tuple_6925::ctor_7a74(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn ctor_fn(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        inner: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
    ) {
        *(this as *mut DomainBase_dafb) = DomainBase_dafb::new();
        (*this).mapper_ = mapper;
        tuple_aa9f::ctor_a7cd(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn ctor_fn(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut string, *const Value)>,
        inner: *mut Domain_Value,
    ) {
        *(this as *mut DomainBase_b413) = DomainBase_b413::new();
        (*this).mapper_ = mapper;
        tuple_Domain_Value::ctor_Domain_Value_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = string_view::__Cr_new_41bb1();
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOf_ValType_789e_Lambda,
        inner: *mut AggregateOfImpl_NumType_1_7ad2,
    ) {
        *(this as *mut DomainBase_477f) = DomainBase_477f::new();
        tuple_774c::ctor_fd25(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = map_function_name;
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOf_FuzzBinopOp_6c6f_Lambda,
        inner: *mut InRangeImpl_i32,
        inner_4: *mut InRangeImpl_i32,
        inner_5: *mut MapImpl_Lambda_InRangeImpl_i32,
    ) {
        *(this as *mut DomainBase_8d27) = DomainBase_8d27::new();
        tuple_InRangeImpl_i32_64c0::ctor_InRangeImpl_i32_246d(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOf_RefType_d3ff_Lambda,
        inner: *mut VariantOfImpl_53a7,
        inner_4: *mut ElementOfImpl_SharedFlag,
        inner_5: *mut ElementOfImpl_Nullability,
    ) {
        *(this as *mut DomainBase_6998) = DomainBase_6998::new();
        tuple_f5b0::ctor_6d45(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOf_SubType_ccc0_Lambda,
        inner: *mut VariantOfImpl_fd79,
        inner_4: *mut ArbitraryImpl_bool,
        inner_5: *mut OneOfImpl_bebd,
    ) {
        *(this as *mut DomainBase_0266) = DomainBase_0266::new();
        tuple_0e87::ctor_b6ad(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOf_ValType_d1cd_Lambda,
        inner: *mut VariantOfImpl_8c94,
    ) {
        *(this as *mut DomainBase_1a5a) = DomainBase_1a5a::new();
        tuple_9af5::ctor_6c0f(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = map_function_name;
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_bool {
        let mut seed = DomainBase_2914::MaybeGetRandomSeed(this as *mut DomainBase_2914, prng);
        if seed.to_bool() {
            return *optional_tuple_bool::__Cr_op_deref_70c4d(&raw mut seed);
        }
        apply_Lambda_ae9c(
            &mut MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_f64 {
        let mut seed = DomainBase_0b2a::MaybeGetRandomSeed(this as *mut DomainBase_0b2a, prng);
        if seed.to_bool() {
            return *optional_tuple_f64::__Cr_op_deref_91187(&raw mut seed);
        }
        apply_Lambda_8563(
            &mut MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn Init(ret: *mut tuple_string, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_tuple_string);
            DomainBase_1879::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_1879, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_string::to_bool(&raw const seed) {
                tuple_string::__Cr_ctor_tuple_string_ref_07300(
                    ret,
                    optional_tuple_string::__Cr_op_deref_d6697(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_9472(
            ret,
            &mut MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        );
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_variant_Flag_Flag {
        let mut seed = DomainBase_8c57::MaybeGetRandomSeed(this as *mut DomainBase_8c57, prng);
        if seed.to_bool() {
            return *optional_tuple_variant_Flag_Flag::__Cr_op_deref_15c42(&raw mut seed);
        }
        apply_Lambda_9bf6(&mut MapImpl_Lambda_1679_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_i8 {
        let mut seed = DomainBase_97b8::MaybeGetRandomSeed(this as *mut DomainBase_97b8, prng);
        if seed.to_bool() {
            return *optional_tuple_i8::__Cr_op_deref_519e0(&raw mut seed);
        }
        __Cr_apply_Lambda_tuple_InRangeImpl_i8_ref_Lambda_ref_tuple_InRangeImpl_i8_ref_1370_1f79a(
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_7e9ad { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_i8 {
        let mut seed = DomainBase_2aef::MaybeGetRandomSeed(this as *mut DomainBase_2aef, prng);
        if seed.to_bool() {
            return *optional_tuple_i8::__Cr_op_deref_519e0(&raw mut seed);
        }
        __Cr_apply_Lambda_tuple_InRangeImpl_i8_ref_Lambda_ref_tuple_InRangeImpl_i8_ref_1370_11175(
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_27c4a { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_e895 {
        let mut seed = DomainBase_8c62::MaybeGetRandomSeed(this as *mut DomainBase_8c62, prng);
        if optional_f4fa::to_bool(&raw const seed) {
            return *optional_f4fa::__Cr_op_deref_2213f(&raw mut seed);
        }
        apply_Lambda_d59f(&mut MapImpl_Lambda_06ff_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_e895 {
        let mut seed = DomainBase_7676::MaybeGetRandomSeed(this as *mut DomainBase_7676, prng);
        if optional_f4fa::to_bool(&raw const seed) {
            return *optional_f4fa::__Cr_op_deref_2213f(&raw mut seed);
        }
        apply_Lambda_777a(&mut MapImpl_Lambda_3ac6_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_i32 {
        let mut seed = DomainBase_dcb6::MaybeGetRandomSeed(this as *mut DomainBase_dcb6, prng);
        if seed.to_bool() {
            return *optional_tuple_i32::__Cr_op_deref_eec9d(&raw mut seed);
        }
        __Cr_apply_Lambda_tuple_InRangeImpl_i32_ref_Lambda_ref_tuple_InRangeImpl_i32_ref_1370_90d58(
            &mut MapImpl_Lambda_InRangeImpl_i32_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_cefd {
        let mut seed = DomainBase_b566::MaybeGetRandomSeed(this as *mut DomainBase_b566, prng);
        if optional_dc40::to_bool(&raw const seed) {
            return *optional_dc40::__Cr_op_deref_14672(&raw mut seed);
        }
        apply_Lambda_046c(&mut MapImpl_Lambda_e246_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_tuple_ElementOfImplCorpusType {
        let mut seed = DomainBase_477f::MaybeGetRandomSeed(this as *mut DomainBase_477f, prng);
        if seed.to_bool() {
            return *optional_581d::__Cr_op_deref_cd0cd(&raw mut seed);
        }
        apply_Lambda_375b(&mut MapImpl_Lambda_e38c_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_i32_i32_tuple_i32 {
        let mut seed = DomainBase_8d27::MaybeGetRandomSeed(this as *mut DomainBase_8d27, prng);
        if seed.to_bool() {
            return *optional_tuple_i32_i32_tuple_i32::__Cr_op_deref_6bf3c(&raw mut seed);
        }
        apply_Lambda_54e5(&mut MapImpl_Lambda_8872_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_7caf {
        let mut seed = DomainBase_6998::MaybeGetRandomSeed(this as *mut DomainBase_6998, prng);
        if optional_5011::to_bool(&raw const seed) {
            return *optional_5011::__Cr_op_deref_b1356(&raw mut seed);
        }
        apply_Lambda_dc5b(&mut MapImpl_Lambda_3383_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn Init(ret: *mut tuple_d73d, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::large!(seed, optional_2562);
            DomainBase_0266::MaybeGetRandomSeed(seed, this as *mut DomainBase_0266, prng);
            let _seed = rt::guard(seed);
            if optional_2562::to_bool(seed) {
                tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(ret, optional_2562::__Cr_op_deref_43b43(seed));
                return;
            }
        }
        apply_Lambda_518c(ret, &mut MapImpl_Lambda_4042_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_);
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_8365 {
        let mut seed = DomainBase_1a5a::MaybeGetRandomSeed(this as *mut DomainBase_1a5a, prng);
        if optional_a48c::to_bool(&raw const seed) {
            return *optional_a48c::__Cr_op_deref_08d2a(&raw mut seed);
        }
        apply_Lambda_b2a3(&mut MapImpl_Lambda_5faa_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn Init(ret: *mut tuple_list_tuple_string_CopyableAny, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_720b);
            DomainBase_9dba::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_9dba, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_720b::to_bool(&raw const seed) {
                tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_bbce9(
                    ret,
                    optional_720b::__Cr_op_deref_96800(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_908b(ret, &mut MapImpl_fn_9d1d_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_);
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn Init(ret: *mut tuple_list_CopyableAny, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_tuple_list_CopyableAny);
            DomainBase_dafb::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_dafb, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_list_CopyableAny::to_bool(&raw const seed) {
                tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_26b79(
                    ret,
                    optional_tuple_list_CopyableAny::__Cr_op_deref_ea865(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_e49a(ret, &mut MapImpl_fn_fb3d_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_);
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Init(ret: *mut tuple_CopyableAny, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_tuple_CopyableAny);
            DomainBase_b413::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_b413, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_CopyableAny::to_bool(&raw const seed) {
                *ret = tuple_CopyableAny::__Cr_new_tuple_CopyableAny_ref_f755c(
                    optional_tuple_CopyableAny::__Cr_op_deref_526be(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_tuple_Domain_Value_ref(
            ret,
            &mut MapImpl_fn_Domain_Value_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_8872_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3383_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_4042_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_7e9ad {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_27c4a {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda {
    pub prng: *mut BitGenRef,
}

impl MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_bool(this: *const Self, inner: *mut ArbitraryImpl_bool) -> tuple_bool {
        tuple_bool::new_bool_0(ArbitraryImpl_bool::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_f64(this: *const Self, inner: *mut ArbitraryImpl_f64) -> tuple_f64 {
        tuple_f64::new_f64_0(ArbitraryImpl_f64::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_string(
        ret: *mut tuple_string,
        this: *const Self,
        inner: *mut ArbitraryImpl_string,
    ) {
        {
            rt::temp!(t_1, string);
            SequenceContainerOfImplBase_727b::Init(
                t_1.p(),
                inner as *mut SequenceContainerOfImplBase_727b,
                *(*this).prng,
            );
            tuple_string::ctor_string_0(ret, t_1.live());
        }
    }
}

impl MapImpl_Lambda_1679_Init_Lambda {
    #[inline]
    pub unsafe fn call_31a9(this: *const Self, inner: *mut OneOfImpl_9ab7) -> tuple_variant_Flag_Flag {
        tuple_variant_Flag_Flag::new_variant_Flag_Flag_0(OneOfImpl_9ab7::Init(inner, *(*this).prng))
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_7e9ad {
    #[inline]
    pub unsafe fn call_InRangeImpl_i8(this: *const Self, inner: *mut InRangeImpl_i8) -> tuple_i8 {
        tuple_i8::new_i8_0(InRangeImpl_i8::Init(inner, *(*this).prng))
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_27c4a {
    #[inline]
    pub unsafe fn call_InRangeImpl_i8(this: *const Self, inner: *mut InRangeImpl_i8) -> tuple_i8 {
        tuple_i8::new_i8_0(InRangeImpl_i8::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_06ff_Init_Lambda {
    #[inline]
    pub unsafe fn call_c1db(this: *const Self, inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8) -> tuple_e895 {
        tuple_e895::new_004e(OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_3ac6_Init_Lambda {
    #[inline]
    pub unsafe fn call_2305(this: *const Self, inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8) -> tuple_e895 {
        tuple_e895::new_004e(OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_Init_Lambda {
    #[inline]
    pub unsafe fn call_InRangeImpl_i32(this: *const Self, inner: *mut InRangeImpl_i32) -> tuple_i32 {
        tuple_i32::new_i32_0(InRangeImpl_i32::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_e246_Init_Lambda {
    #[inline]
    pub unsafe fn call_16fd(
        this: *const Self,
        inner: *mut ElementOfImpl_WasmOpcode,
        inner_2: *mut ElementOfImpl_WasmOpcode,
        inner_3: *mut InRangeImpl_u8,
        inner_4: *mut InRangeImpl_u8,
        inner_5: *mut ElementOfImpl_WasmOpcode,
        inner_6: *mut ElementOfImpl_WasmOpcode,
        inner_7: *mut InRangeImpl_u8,
        inner_8: *mut InRangeImpl_u8,
        inner_9: *mut ElementOfImpl_WasmOpcode,
        inner_10: *mut InRangeImpl_u8,
        inner_11: *mut ArbitraryImpl_bool,
        inner_12: *mut ElementOfImpl_WasmOpcode,
        inner_13: *mut ArbitraryImpl_bool,
    ) -> tuple_cefd {
        tuple_cefd::new_3a82(
            ElementOfImpl_WasmOpcode::Init(inner, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_2, *(*this).prng),
            InRangeImpl_u8::Init(inner_3, *(*this).prng),
            InRangeImpl_u8::Init(inner_4, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_5, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_6, *(*this).prng),
            InRangeImpl_u8::Init(inner_7, *(*this).prng),
            InRangeImpl_u8::Init(inner_8, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_9, *(*this).prng),
            InRangeImpl_u8::Init(inner_10, *(*this).prng),
            ArbitraryImpl_bool::Init(inner_11, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_12, *(*this).prng),
            ArbitraryImpl_bool::Init(inner_13, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_e38c_Init_Lambda {
    #[inline]
    pub unsafe fn call_6456(
        this: *const Self,
        inner: *mut AggregateOfImpl_NumType_1_7ad2,
    ) -> tuple_tuple_ElementOfImplCorpusType {
        tuple_tuple_ElementOfImplCorpusType::new_tuple_ElementOfImplCorpusType_0(AggregateOfImpl_NumType_1_7ad2::Init(
            inner,
            *(*this).prng,
        ))
    }
}

impl MapImpl_Lambda_8872_Init_Lambda {
    #[inline]
    pub unsafe fn call_InRangeImpl_i32_68ce(
        this: *const Self,
        inner: *mut InRangeImpl_i32,
        inner_2: *mut InRangeImpl_i32,
        inner_3: *mut MapImpl_Lambda_InRangeImpl_i32,
    ) -> tuple_i32_i32_tuple_i32 {
        tuple_i32_i32_tuple_i32::new_i32_i32_tuple_i32_0(
            InRangeImpl_i32::Init(inner, *(*this).prng),
            InRangeImpl_i32::Init(inner_2, *(*this).prng),
            MapImpl_Lambda_InRangeImpl_i32::Init(inner_3, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_3383_Init_Lambda {
    #[inline]
    pub unsafe fn call_4a4f(
        this: *const Self,
        inner: *mut VariantOfImpl_53a7,
        inner_2: *mut ElementOfImpl_SharedFlag,
        inner_3: *mut ElementOfImpl_Nullability,
    ) -> tuple_7caf {
        tuple_7caf::new_1c3c(
            VariantOfImpl_53a7::Init(inner, *(*this).prng),
            ElementOfImpl_SharedFlag::Init(inner_2, *(*this).prng),
            ElementOfImpl_Nullability::Init(inner_3, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_4042_Init_Lambda {
    #[inline]
    pub unsafe fn call_8c92(
        ret: *mut tuple_d73d,
        this: *const Self,
        inner: *mut VariantOfImpl_fd79,
        inner_2: *mut ArbitraryImpl_bool,
        inner_3: *mut OneOfImpl_bebd,
    ) {
        {
            rt::large_temp!(t_1, variant_00fe);
            VariantOfImpl_fd79::Init(t_1.p(), inner, *(*this).prng);
            tuple_d73d::ctor_1d01(
                ret,
                t_1.live(),
                &mut ArbitraryImpl_bool::Init(inner_2, *(*this).prng),
                &mut OneOfImpl_bebd::Init(inner_3, *(*this).prng),
            );
        }
    }
}

impl MapImpl_Lambda_5faa_Init_Lambda {
    #[inline]
    pub unsafe fn call_992b(this: *const Self, inner: *mut VariantOfImpl_8c94) -> tuple_8365 {
        tuple_8365::new_96ca(&mut VariantOfImpl_8c94::Init(inner, *(*this).prng))
    }
}

impl MapImpl_fn_9d1d_Init_Lambda {
    #[inline]
    pub unsafe fn call_084d(
        ret: *mut tuple_list_tuple_string_CopyableAny,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl_map_string_Value_0029,
    ) {
        {
            rt::temp!(t_1, list_tuple_string_CopyableAny);
            AssociativeContainerOfImpl_map_string_Value_0029::Init(t_1.p(), inner, *(*this).prng);
            tuple_list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny_0(ret, t_1.live());
        }
    }
}

impl MapImpl_fn_fb3d_Init_Lambda {
    #[inline]
    pub unsafe fn call_613a(
        ret: *mut tuple_list_CopyableAny,
        this: *const Self,
        inner: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
    ) {
        {
            rt::temp!(t_1, list_CopyableAny);
            SequenceContainerOfImplBase_b9c3::Init(
                t_1.p(),
                inner as *mut SequenceContainerOfImplBase_b9c3,
                *(*this).prng,
            );
            tuple_list_CopyableAny::ctor_list_CopyableAny_0(ret, t_1.live());
        }
    }
}

impl MapImpl_fn_Domain_Value_Init_Lambda {
    #[inline]
    pub unsafe fn call_Domain_Value(ret: *mut tuple_CopyableAny, this: *const Self, inner: *mut Domain_Value) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), inner, *(*this).prng);
            tuple_CopyableAny::new_CopyableAny_0(t_1.live())
        };
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_bool,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_95ef2(MapImpl_Lambda_ArbitraryImpl_bool_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_f64,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_f6282(MapImpl_Lambda_ArbitraryImpl_f64_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_fd730(MapImpl_Lambda_ArbitraryImpl_string_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_variant_Flag_Flag,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_8c951(MapImpl_Lambda_1679_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_2c454(internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_f14ad {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_4528b(internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_35321 {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_e895,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_2deb4(MapImpl_Lambda_06ff_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_e895,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_ae99c(MapImpl_Lambda_3ac6_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_de445(MapImpl_Lambda_InRangeImpl_i32_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_cefd,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_13_Lambda_Lambda_54_ed0f1(MapImpl_Lambda_e246_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_tuple_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_e33e9(MapImpl_Lambda_e38c_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_i32_i32_tuple_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_3_Lambda_Lambda_54_c238c(MapImpl_Lambda_8872_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_7caf,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_3_Lambda_Lambda_54_bf2cc(MapImpl_Lambda_3383_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_d73d,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_3_Lambda_Lambda_54_5bc41(MapImpl_Lambda_4042_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_8365,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_8a593(MapImpl_Lambda_5faa_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_list_tuple_string_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_a4062(MapImpl_fn_9d1d_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_list_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_3c120(MapImpl_fn_fb3d_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_CopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_f8f07(MapImpl_fn_Domain_Value_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_8872_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_8872,
    pub val: *mut tuple_i32_i32_tuple_i32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_e246,
    pub val: *mut tuple_cefd,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3383_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_3383,
    pub val: *mut tuple_7caf,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value_Mutate_Lambda {
    pub this_: *mut MapImpl_fn_Domain_Value,
    pub val: *mut tuple_CopyableAny,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d_Mutate_Lambda {
    pub this_: *mut MapImpl_fn_fb3d,
    pub val: *mut tuple_list_CopyableAny,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_5faa,
    pub val: *mut tuple_8365,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_ArbitraryImpl_bool,
    pub val: *mut tuple_bool,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_e38c,
    pub val: *mut tuple_tuple_ElementOfImplCorpusType,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_06ff,
    pub val: *mut tuple_e895,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_ArbitraryImpl_f64,
    pub val: *mut tuple_f64,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_f14ad {
    pub this_: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    pub val: *mut tuple_i8,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d_Mutate_Lambda {
    pub this_: *mut MapImpl_fn_9d1d,
    pub val: *mut tuple_list_tuple_string_CopyableAny,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_4042_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_4042,
    pub val: *mut tuple_d73d,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_35321 {
    pub this_: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    pub val: *mut tuple_i8,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_ArbitraryImpl_string,
    pub val: *mut tuple_string,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_1679,
    pub val: *mut tuple_variant_Flag_Flag,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_3ac6,
    pub val: *mut tuple_e895,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_InRangeImpl_i32,
    pub val: *mut tuple_i32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl MapImpl_Lambda_ArbitraryImpl_bool_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ArbitraryImpl_bool::Mutate(
            get_0_ArbitraryImpl_bool(&raw mut (*(*this).this_).inner_),
            get_0_bool((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ArbitraryImpl_f64::Mutate(
            get_0_ArbitraryImpl_f64(&raw mut (*(*this).this_).inner_),
            get_0_f64((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ContainerOfImplBase_80f1::Mutate(
            get_0_ArbitraryImpl_string(&raw mut (*(*this).this_).inner_) as *mut ContainerOfImplBase_80f1,
            get_0_string((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_1679_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        OneOfImpl_9ab7::Mutate(
            get_0_9b73(&raw mut (*(*this).this_).inner_),
            get_0_variant_Flag_Flag((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_35321 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        InRangeImpl_i8::Mutate(
            get_0_InRangeImpl_i8(&raw mut (*(*this).this_).inner_),
            get_0_i8((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_f14ad {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        InRangeImpl_i8::Mutate(
            get_0_InRangeImpl_i8(&raw mut (*(*this).this_).inner_),
            get_0_i8((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_3ac6_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::Mutate(
            get_0_b6b8(&raw mut (*(*this).this_).inner_),
            get_0_dbcb((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_06ff_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::Mutate(
            get_0_b6b8(&raw mut (*(*this).this_).inner_),
            get_0_dbcb((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        InRangeImpl_i32::Mutate(
            get_0_InRangeImpl_i32(&raw mut (*(*this).this_).inner_),
            get_0_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_e246_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_1c89(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
        I_6: integral_constant_usize_5,
        I_7: integral_constant_usize_6,
        I_8: integral_constant_usize_7,
        I_9: integral_constant_usize_8,
        I_10: integral_constant_usize_9,
        I_11: integral_constant_usize_10,
        I_12: integral_constant_usize_11,
        I_13: integral_constant_usize_12,
    ) {
        ElementOfImpl_WasmOpcode::Mutate(
            get_0_abab(&raw mut (*(*this).this_).inner_),
            get_0_70ce((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_WasmOpcode::Mutate(
            get_1_8e83(&raw mut (*(*this).this_).inner_),
            get_1_38fe((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_u8::Mutate(
            get_2_6d11(&raw mut (*(*this).this_).inner_),
            get_2_7c2a((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_u8::Mutate(
            get_3_1d8a(&raw mut (*(*this).this_).inner_),
            get_3_5b7e((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_WasmOpcode::Mutate(
            get_4_45c5(&raw mut (*(*this).this_).inner_),
            get_4_178a((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_WasmOpcode::Mutate(
            get_5_8fcf(&raw mut (*(*this).this_).inner_),
            get_5_c932((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_u8::Mutate(
            get_6_07f0(&raw mut (*(*this).this_).inner_),
            get_6_d5c4((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_u8::Mutate(
            get_7_f802(&raw mut (*(*this).this_).inner_),
            get_7_dab4((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_WasmOpcode::Mutate(
            get_8_8c27(&raw mut (*(*this).this_).inner_),
            get_8_8028((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_u8::Mutate(
            get_9_c19e(&raw mut (*(*this).this_).inner_),
            get_9_c320((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImpl_bool::Mutate(
            get_10_b0ac(&raw mut (*(*this).this_).inner_),
            get_10_8198((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_WasmOpcode::Mutate(
            get_11_b5d8(&raw mut (*(*this).this_).inner_),
            get_11_4c07((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImpl_bool::Mutate(
            get_12_8061(&raw mut (*(*this).this_).inner_),
            get_12_6053((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_e38c_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        AggregateOfImpl_NumType_1_7ad2::Mutate(
            get_0_844e(&raw mut (*(*this).this_).inner_),
            get_0_tuple_ElementOfImplCorpusType((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_8872_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_a61f(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        InRangeImpl_i32::Mutate(
            get_0_fc86(&raw mut (*(*this).this_).inner_),
            get_0_i32_i32_tuple_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl_i32::Mutate(
            get_1_a8ed(&raw mut (*(*this).this_).inner_),
            get_1_i32_i32_tuple_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        MapImpl_Lambda_InRangeImpl_i32::Mutate(
            get_2_3947(&raw mut (*(*this).this_).inner_),
            get_2_i32_i32_tuple_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_3383_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_65de(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        VariantOfImpl_53a7::Mutate(
            get_0_e3d8(&raw mut (*(*this).this_).inner_),
            get_0_3473((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_SharedFlag::Mutate(
            get_1_698f(&raw mut (*(*this).this_).inner_),
            get_1_efae((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_Nullability::Mutate(
            get_2_ba36(&raw mut (*(*this).this_).inner_),
            get_2_477f((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_4042_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_d0d6(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        VariantOfImpl_fd79::Mutate(
            get_0_db84(&raw mut (*(*this).this_).inner_),
            get_0_28c0((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImpl_bool::Mutate(
            get_1_9dfb(&raw mut (*(*this).this_).inner_),
            get_1_e8c6((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        OneOfImpl_bebd::Mutate(
            get_2_a0d0(&raw mut (*(*this).this_).inner_),
            get_2_6ddf((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_5faa_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        VariantOfImpl_8c94::Mutate(
            get_0_0bdb(&raw mut (*(*this).this_).inner_),
            get_0_5cb5((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_9d1d_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ContainerOfImplBase_7ef9::Mutate(
            get_0_2b3d(&raw mut (*(*this).this_).inner_) as *mut ContainerOfImplBase_7ef9,
            get_0_list_tuple_string_CopyableAny((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_fb3d_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ContainerOfImplBase_69ee::Mutate(
            get_0_67d7(&raw mut (*(*this).this_).inner_) as *mut ContainerOfImplBase_69ee,
            get_0_list_CopyableAny((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_Domain_Value_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        Domain_Value::Mutate(
            get_0_Domain_Value(&raw mut (*(*this).this_).inner_),
            get_0_CopyableAny((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const tuple_bool) {
        internal_ApplyIndex_1_Lambda_Lambda_54_76ab7(
            ret,
            MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda { this_: this, v },
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const tuple_f64) {
        internal_ApplyIndex_1_Lambda_Lambda_54_ff0af(
            ret,
            MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda { this_: this, v },
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const tuple_string) {
        internal_ApplyIndex_1_Lambda_Lambda_54_b6eab(
            ret,
            MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda { this_: this, v },
        );
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_variant_Flag_Flag) -> Flags {
        internal_ApplyIndex_1_Lambda_Lambda_54_245aa(MapImpl_Lambda_1679_GetValue_Lambda { this_: this, v })
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_i8) -> u8 {
        internal_ApplyIndex_1_Lambda_Lambda_54_9a254(internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 {
            this_: this,
            v,
        })
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_i8) -> u16 {
        internal_ApplyIndex_1_Lambda_Lambda_54_1b56d(internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa {
            this_: this,
            v,
        })
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_e895) -> u8 {
        internal_ApplyIndex_1_Lambda_Lambda_54_349bd(MapImpl_Lambda_06ff_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_e895) -> u16 {
        internal_ApplyIndex_1_Lambda_Lambda_54_2772d(MapImpl_Lambda_3ac6_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_i32) -> bool {
        internal_ApplyIndex_1_Lambda_Lambda_54_a42b2(MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_cefd) -> FuzzExtMulPairwiseTree {
        internal_ApplyIndex_13_Lambda_Lambda_54_c56f0(MapImpl_Lambda_e246_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_tuple_ElementOfImplCorpusType) -> ValType {
        internal_ApplyIndex_1_Lambda_Lambda_54_01247(MapImpl_Lambda_e38c_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_i32_i32_tuple_i32) -> FuzzBinopOp {
        internal_ApplyIndex_3_Lambda_Lambda_54_e294d(MapImpl_Lambda_8872_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_7caf) -> RefType {
        internal_ApplyIndex_3_Lambda_Lambda_54_28bf5(MapImpl_Lambda_3383_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut SubType, this: *const Self, v: *const tuple_d73d) {
        internal_ApplyIndex_3_Lambda_Lambda_54_7b7d7(ret, MapImpl_Lambda_4042_GetValue_Lambda { this_: this, v });
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_8365) -> ValType {
        internal_ApplyIndex_1_Lambda_Lambda_54_588df(MapImpl_Lambda_5faa_GetValue_Lambda { this_: this, v })
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const tuple_list_tuple_string_CopyableAny) {
        internal_ApplyIndex_1_Lambda_Lambda_54_c700f(ret, MapImpl_fn_9d1d_GetValue_Lambda { this_: this, v });
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const tuple_list_CopyableAny) {
        internal_ApplyIndex_1_Lambda_Lambda_54_e35a8(ret, MapImpl_fn_fb3d_GetValue_Lambda { this_: this, v });
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn GetValue(ret: *mut string, this: *const Self, v: *const tuple_CopyableAny) {
        internal_ApplyIndex_1_Lambda_Lambda_54_a45cd(ret, MapImpl_fn_Domain_Value_GetValue_Lambda { this_: this, v });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_8872_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_8872,
    pub v: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_e246,
    pub v: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3383_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_3383,
    pub v: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value_GetValue_Lambda {
    pub this_: *const MapImpl_fn_Domain_Value,
    pub v: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d_GetValue_Lambda {
    pub this_: *const MapImpl_fn_fb3d,
    pub v: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_5faa,
    pub v: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_bool,
    pub v: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_e38c,
    pub v: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_06ff,
    pub v: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_f64,
    pub v: *const tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 {
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    pub v: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d_GetValue_Lambda {
    pub this_: *const MapImpl_fn_9d1d,
    pub v: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_4042_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_4042,
    pub v: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa {
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    pub v: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_string,
    pub v: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_1679,
    pub v: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_3ac6,
    pub v: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_InRangeImpl_i32,
    pub v: *const tuple_i32,
}

impl MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        ArbitraryJsonPrimitive_bool_Lambda::call(
            ret,
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_0_ArbitraryImpl_bool_1094(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_0_bool_1094((*this).v),
            ),
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        ArbitraryJsonPrimitive_f64_Lambda::call(
            ret,
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_f64_f64::GetValue(
                get_0_ArbitraryImpl_f64_1094(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_f64_f64,
                *get_0_f64_1094((*this).v),
            ),
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, string);
            ArbitraryJsonPrimitive_string_Lambda::call(ret, &raw const (*(*this).this_).mapper_, {
                ContainerOfImplBase_80f1::GetValue(
                    t_1.p(),
                    get_0_ArbitraryImpl_string_1094(&raw const (*(*this).this_).inner_)
                        as *const ContainerOfImplBase_80f1,
                    get_0_string_1094((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_1679_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Flags {
        ArbitraryFlags_Lambda_54::call_Flag(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_9ab7::GetValue(
                get_0_daad(&raw const (*(*this).this_).inner_),
                get_0_variant_Flag_Flag_1094((*this).v),
            ),
        )
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u16 {
        ArbitraryBytes_u16_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                get_0_InRangeImpl_i8_1094(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_i8_i8,
                *get_0_i8_1094((*this).v),
            ),
        )
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u8 {
        ArbitraryBytes_u8_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                get_0_InRangeImpl_i8_1094(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_i8_i8,
                *get_0_i8_1094((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_3ac6_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u16 {
        ArbitraryBytes_u16_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue(
                get_0_c635(&raw const (*(*this).this_).inner_),
                get_0_7dbe((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_06ff_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u8 {
        ArbitraryBytes_u8_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue(
                get_0_c635(&raw const (*(*this).this_).inner_),
                get_0_7dbe((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        ArbitraryBinopStructure_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_0_InRangeImpl_i32_1094(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_i32_i32,
                *get_0_i32_1094((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_e246_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_2a2c(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
        I_5: integral_constant_usize_4,
        I_6: integral_constant_usize_5,
        I_7: integral_constant_usize_6,
        I_8: integral_constant_usize_7,
        I_9: integral_constant_usize_8,
        I_10: integral_constant_usize_9,
        I_11: integral_constant_usize_10,
        I_12: integral_constant_usize_11,
        I_13: integral_constant_usize_12,
    ) -> FuzzExtMulPairwiseTree {
        ExtMulPairwiseTree_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            ElementOfImpl_WasmOpcode::GetValue(get_0_3260(&raw const (*(*this).this_).inner_), *get_0_59d6((*this).v)),
            ElementOfImpl_WasmOpcode::GetValue(get_1_ab47(&raw const (*(*this).this_).inner_), *get_1_7298((*this).v)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_2_ae75(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u8_u8,
                *get_2_025d((*this).v),
            ),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_3_b773(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u8_u8,
                *get_3_1b65((*this).v),
            ),
            ElementOfImpl_WasmOpcode::GetValue(get_4_3452(&raw const (*(*this).this_).inner_), *get_4_c576((*this).v)),
            ElementOfImpl_WasmOpcode::GetValue(get_5_cf17(&raw const (*(*this).this_).inner_), *get_5_c81b((*this).v)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_6_da95(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u8_u8,
                *get_6_fbc9((*this).v),
            ),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_7_b030(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u8_u8,
                *get_7_e085((*this).v),
            ),
            ElementOfImpl_WasmOpcode::GetValue(get_8_2551(&raw const (*(*this).this_).inner_), *get_8_62d7((*this).v)),
            DomainBase_InRangeImpl_u8_u8::GetValue(
                get_9_2ea2(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u8_u8,
                *get_9_2301((*this).v),
            ),
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_10_8879(&raw const (*(*this).this_).inner_) as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_10_d1a0((*this).v),
            ),
            ElementOfImpl_WasmOpcode::GetValue(
                get_11_4729(&raw const (*(*this).this_).inner_),
                *get_11_9edb((*this).v),
            ),
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                get_12_f33a(&raw const (*(*this).this_).inner_) as *const DomainBase_ArbitraryImpl_bool_bool,
                *get_12_0558((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_e38c_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> ValType {
        ConstructorOf_ValType_789e_Lambda::call_NumType(
            &raw const (*(*this).this_).mapper_,
            AggregateOfImpl_NumType_1_7ad2::GetValue(
                get_0_02e6(&raw const (*(*this).this_).inner_),
                get_0_tuple_ElementOfImplCorpusType_1094((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_8872_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_1306(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> FuzzBinopOp {
        ConstructorOf_FuzzBinopOp_6c6f_Lambda::call_i32_i32_bool(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_0_e134(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_i32_i32,
                *get_0_i32_i32_tuple_i32_1094((*this).v),
            ),
            DomainBase_InRangeImpl_i32_i32::GetValue(
                get_1_fd32(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_i32_i32,
                *get_1_i32_i32_tuple_i32_1094((*this).v),
            ),
            MapImpl_Lambda_InRangeImpl_i32::GetValue(
                get_2_a49b(&raw const (*(*this).this_).inner_),
                get_2_i32_i32_tuple_i32_1094((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_3383_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_56e5(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) -> RefType {
        ConstructorOf_RefType_d3ff_Lambda::call_7cf8(
            &raw const (*(*this).this_).mapper_,
            VariantOfImpl_53a7::GetValue(get_0_1319(&raw const (*(*this).this_).inner_), get_0_e12d((*this).v)),
            ElementOfImpl_SharedFlag::GetValue(get_1_6275(&raw const (*(*this).this_).inner_), *get_1_f527((*this).v)),
            ElementOfImpl_Nullability::GetValue(get_2_8a2d(&raw const (*(*this).this_).inner_), *get_2_b0b8((*this).v)),
        )
    }
}

impl MapImpl_Lambda_4042_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_0635(
        ret: *mut SubType,
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, variant_FunctionType_a37b);
            ConstructorOf_SubType_ccc0_Lambda::call_0dbb(
                ret,
                &raw const (*(*this).this_).mapper_,
                {
                    VariantOfImpl_fd79::GetValue(
                        t_1.p(),
                        get_0_7aeb(&raw const (*(*this).this_).inner_),
                        get_0_a029((*this).v),
                    );
                    t_1.live()
                },
                &mut DomainBase_ArbitraryImpl_bool_bool::GetValue(
                    get_1_5fd1(&raw const (*(*this).this_).inner_) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_827e((*this).v),
                ),
                &mut OneOfImpl_bebd::GetValue(get_2_fa6f(&raw const (*(*this).this_).inner_), get_2_9c2a((*this).v)),
            );
        }
    }
}

impl MapImpl_Lambda_5faa_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> ValType {
        ConstructorOf_ValType_d1cd_Lambda::call_variant_NumType_RefType(
            &raw const (*(*this).this_).mapper_,
            &mut VariantOfImpl_8c94::GetValue(get_0_c0c3(&raw const (*(*this).this_).inner_), get_0_d9c5((*this).v)),
        )
    }
}

impl MapImpl_fn_9d1d_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, map_string_Value);
            rt::known((*(*this).this_).mapper_)(ret, {
                ContainerOfImplBase_7ef9::GetValue(
                    t_1.p(),
                    get_0_4475(&raw const (*(*this).this_).inner_) as *const ContainerOfImplBase_7ef9,
                    get_0_list_tuple_string_CopyableAny_1094((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_fb3d_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, __Cr_vector_Value_e452e);
            rt::known((*(*this).this_).mapper_)(ret, {
                ContainerOfImplBase_69ee::GetValue(
                    t_1.p(),
                    get_0_a250(&raw const (*(*this).this_).inner_) as *const ContainerOfImplBase_69ee,
                    get_0_list_CopyableAny_1094((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_Domain_Value_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut string, this: *const Self, I: integral_constant_usize_0) {
        {
            rt::temp!(t_1, Value);
            rt::known((*(*this).this_).mapper_)(ret, {
                Domain_Value::GetValue(
                    t_1.p(),
                    get_0_Domain_Value_1094(&raw const (*(*this).this_).inner_),
                    get_0_CopyableAny_1094((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const Value) -> optional_tuple_bool {
        optional_tuple_bool::new(nullopt)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const Value) -> optional_tuple_f64 {
        optional_tuple_f64::new(nullopt)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_tuple_string, this: *const Self, p1: *const Value) {
        *ret = optional_tuple_string::new(nullopt);
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const Flags) -> optional_tuple_variant_Flag_Flag {
        optional_tuple_variant_Flag_Flag::new(nullopt)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const u8) -> optional_tuple_i8 { optional_tuple_i8::new(nullopt) }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const u16) -> optional_tuple_i8 { optional_tuple_i8::new(nullopt) }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const u8) -> optional_f4fa { optional_f4fa::new(nullopt) }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const u16) -> optional_f4fa { optional_f4fa::new(nullopt) }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const bool) -> optional_tuple_i32 {
        optional_tuple_i32::new(nullopt)
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const FuzzExtMulPairwiseTree) -> optional_dc40 {
        optional_dc40::new(nullopt)
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const ValType) -> optional_581d { optional_581d::new(nullopt) }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const FuzzBinopOp) -> optional_tuple_i32_i32_tuple_i32 {
        optional_tuple_i32_i32_tuple_i32::new(nullopt)
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const RefType) -> optional_5011 { optional_5011::new(nullopt) }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_2562, this: *const Self, p1: *const SubType) {
        *ret = optional_2562::new(nullopt);
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, p1: *const ValType) -> optional_a48c { optional_a48c::new(nullopt) }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_720b, this: *const Self, p1: *const Value) {
        *ret = optional_720b::new(nullopt);
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_tuple_list_CopyableAny, this: *const Self, p1: *const Value) {
        *ret = optional_tuple_list_CopyableAny::new(nullopt);
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_tuple_CopyableAny, this: *const Self, p1: *const string) {
        *ret = optional_tuple_CopyableAny::new_nullopt_t(nullopt);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_ArbitraryImpl_bool {
        MappedPrinter_Lambda_ArbitraryImpl_bool {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_ArbitraryImpl_f64 {
        MappedPrinter_Lambda_ArbitraryImpl_f64 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_ArbitraryImpl_string {
        MappedPrinter_Lambda_ArbitraryImpl_string {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_116f {
        MappedPrinter_Lambda_116f {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf {
        internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec {
        internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_9663 {
        MappedPrinter_Lambda_9663 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_c74d {
        MappedPrinter_Lambda_c74d {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_InRangeImpl_i32 {
        MappedPrinter_Lambda_InRangeImpl_i32 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_6af3 {
        MappedPrinter_Lambda_6af3 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_83de {
        MappedPrinter_Lambda_83de {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_8b28 {
        MappedPrinter_Lambda_8b28 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_4ce7 {
        MappedPrinter_Lambda_4ce7 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_1552 {
        MappedPrinter_Lambda_1552 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_82ab {
        MappedPrinter_Lambda_82ab {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_fn_b300 {
        MappedPrinter_fn_b300 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_fn_e17f {
        MappedPrinter_fn_e17f {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_fn_Domain_Value {
        MappedPrinter_fn_Domain_Value {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_bool {
        ParseWithDomainTuple_ArbitraryImpl_bool(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_f64 {
        ParseWithDomainTuple_ArbitraryImpl_f64(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_tuple_string, this: *const Self, obj: *const IRObject) {
        ParseWithDomainTuple_ArbitraryImpl_string(ret, &raw const (*this).inner_, obj, 0);
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_variant_Flag_Flag {
        ParseWithDomainTuple_d299(&raw const (*this).inner_, obj, 0)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_i8 {
        ParseWithDomainTuple_InRangeImpl_i8(&raw const (*this).inner_, obj, 0)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_i8 {
        ParseWithDomainTuple_InRangeImpl_i8(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_f4fa {
        ParseWithDomainTuple_55a2(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_f4fa {
        ParseWithDomainTuple_55a2(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_i32 {
        ParseWithDomainTuple_InRangeImpl_i32(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_dc40 {
        ParseWithDomainTuple_9a57(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_581d {
        ParseWithDomainTuple_2b79(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_i32_i32_tuple_i32 {
        ParseWithDomainTuple_InRangeImpl_i32_8f61(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_5011 {
        ParseWithDomainTuple_78c5(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_2562, this: *const Self, obj: *const IRObject) {
        ParseWithDomainTuple_73e0(ret, &raw const (*this).inner_, obj, 0);
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_a48c {
        ParseWithDomainTuple_ed81(&raw const (*this).inner_, obj, 0)
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_720b, this: *const Self, obj: *const IRObject) {
        ParseWithDomainTuple_41d1(ret, &raw const (*this).inner_, obj, 0);
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_tuple_list_CopyableAny, this: *const Self, obj: *const IRObject) {
        ParseWithDomainTuple_fdf6(ret, &raw const (*this).inner_, obj, 0);
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_tuple_CopyableAny, this: *const Self, obj: *const IRObject) {
        ParseWithDomainTuple_Domain_Value(ret, &raw const (*this).inner_, obj, 0);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_bool) {
        SerializeWithDomainTuple_ArbitraryImpl_bool(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_f64) {
        SerializeWithDomainTuple_ArbitraryImpl_f64(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_string) {
        SerializeWithDomainTuple_ArbitraryImpl_string(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_variant_Flag_Flag) {
        SerializeWithDomainTuple_b2cb(ret, &raw const (*this).inner_, v);
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_i8) {
        SerializeWithDomainTuple_InRangeImpl_i8(ret, &raw const (*this).inner_, v);
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_i8) {
        SerializeWithDomainTuple_InRangeImpl_i8(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_e895) {
        SerializeWithDomainTuple_684a(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_e895) {
        SerializeWithDomainTuple_684a(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_i32) {
        SerializeWithDomainTuple_InRangeImpl_i32(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_cefd) {
        SerializeWithDomainTuple_2e2e(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple_tuple_ElementOfImplCorpusType,
    ) {
        SerializeWithDomainTuple_7e3b(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_i32_i32_tuple_i32) {
        SerializeWithDomainTuple_InRangeImpl_i32_70ab(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_7caf) {
        SerializeWithDomainTuple_7e8f(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_d73d) {
        SerializeWithDomainTuple_5d71(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_8365) {
        SerializeWithDomainTuple_e702(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple_list_tuple_string_CopyableAny,
    ) {
        SerializeWithDomainTuple_02fc(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_list_CopyableAny) {
        SerializeWithDomainTuple_8427(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_CopyableAny) {
        SerializeWithDomainTuple_Domain_Value(ret, &raw const (*this).inner_, v);
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_bool) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_9f804(MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_f64) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_3ec85(MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_string) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_7665b(MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_variant_Flag_Flag,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_070fe(MapImpl_Lambda_1679_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_i8) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_8c90d(
            internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_d5534 {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        _result.forget();
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_i8) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_f0c5e(
            internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_47a11 {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        _result.forget();
    }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_e895) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_4ef0e(MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_e895) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_732ce(MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_i32) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_3195a(MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_cefd) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_13_Lambda_Lambda_54_198a7(MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_8cac0(MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_i32_i32_tuple_i32,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_3_Lambda_Lambda_54_1e3ef(MapImpl_Lambda_8872_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_7caf) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_3_Lambda_Lambda_54_3a0ca(MapImpl_Lambda_3383_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_d73d) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_3_Lambda_Lambda_54_0c06b(MapImpl_Lambda_4042_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_8365) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_aae58(MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_list_tuple_string_CopyableAny,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_66281(MapImpl_fn_9d1d_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_list_CopyableAny,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_2b3eb(MapImpl_fn_fb3d_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_CopyableAny) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_c7bec(MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_8872_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_8872,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3383_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_3383,
    pub corpus_value: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_fn_Domain_Value,
    pub corpus_value: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_fn_fb3d,
    pub corpus_value: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_5faa,
    pub corpus_value: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_bool,
    pub corpus_value: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_e38c,
    pub corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_06ff,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_f64,
    pub corpus_value: *const tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_d5534 {
    pub result: *mut Status,
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_fn_9d1d,
    pub corpus_value: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_4042_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_4042,
    pub corpus_value: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_47a11 {
    pub result: *mut Status,
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_string,
    pub corpus_value: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_1679,
    pub corpus_value: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_3ac6,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_InRangeImpl_i32,
    pub corpus_value: *const tuple_i32,
}

impl MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_1679_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_47a11 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_aebca::call(&internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_aebca { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value });
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_d5534 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_9bb15::call(&internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_9bb15 { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value });
    }
}

impl MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_c3b0(
        this: *const Self,
        mut I: integral_constant_usize_0,
        mut I_2: integral_constant_usize_1,
        mut I_3: integral_constant_usize_2,
        mut I_4: integral_constant_usize_3,
        mut I_5: integral_constant_usize_4,
        mut I_6: integral_constant_usize_5,
        mut I_7: integral_constant_usize_6,
        mut I_8: integral_constant_usize_7,
        mut I_9: integral_constant_usize_8,
        mut I_10: integral_constant_usize_9,
        mut I_11: integral_constant_usize_10,
        mut I_12: integral_constant_usize_11,
        mut I_13: integral_constant_usize_12,
    ) {
        let t_1: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c60ca =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c60ca {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c60ca::call(&raw const t_1);
        let t_2: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_89778 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_89778 {
                result: (*this).result,
                I: &raw mut I_2,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_89778::call(&raw const t_2);
        let t_3: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_e86ed =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_e86ed {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_e86ed::call(&raw const t_3);
        let t_4: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_81548 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_81548 {
                result: (*this).result,
                I: &raw mut I_4,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_81548::call(&raw const t_4);
        let t_5: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_cf687 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_cf687 {
                result: (*this).result,
                I: &raw mut I_5,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_cf687::call(&raw const t_5);
        let t_6: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_f7291 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_f7291 {
                result: (*this).result,
                I: &raw mut I_6,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_f7291::call(&raw const t_6);
        let t_7: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_85ef4 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_85ef4 {
                result: (*this).result,
                I: &raw mut I_7,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_85ef4::call(&raw const t_7);
        let t_8: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_b174a =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_b174a {
                result: (*this).result,
                I: &raw mut I_8,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_b174a::call(&raw const t_8);
        let t_9: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c0d18 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c0d18 {
                result: (*this).result,
                I: &raw mut I_9,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c0d18::call(&raw const t_9);
        let t_10: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_875f3 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_875f3 {
                result: (*this).result,
                I: &raw mut I_10,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_875f3::call(&raw const t_10);
        let t_11: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_1d30a =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_1d30a {
                result: (*this).result,
                I: &raw mut I_11,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_1d30a::call(&raw const t_11);
        let t_12: internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_dce89 =
            internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_dce89 {
                result: (*this).result,
                I: &raw mut I_12,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_dce89::call(&raw const t_12);
        internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_11a4b::call(
            &internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_11a4b {
                result: (*this).result,
                I: &raw mut I_13,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_8872_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_6e81(
        this: *const Self,
        mut I: integral_constant_usize_0,
        mut I_2: integral_constant_usize_1,
        mut I_3: integral_constant_usize_2,
    ) {
        let t_1: internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_983dd =
            internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_983dd {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_983dd::call(&raw const t_1);
        let t_2: internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_4534f =
            internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_4534f {
                result: (*this).result,
                I: &raw mut I_2,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_4534f::call(&raw const t_2);
        internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_0a0f3::call(
            &internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_0a0f3 {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_3383_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_5f83(
        this: *const Self,
        mut I: integral_constant_usize_0,
        mut I_2: integral_constant_usize_1,
        mut I_3: integral_constant_usize_2,
    ) {
        let t_1: internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_f6058 =
            internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_f6058 {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_f6058::call(&raw const t_1);
        let t_2: internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_2479c =
            internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_2479c {
                result: (*this).result,
                I: &raw mut I_2,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_2479c::call(&raw const t_2);
        internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_1f1c1::call(
            &internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_1f1c1 {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_4042_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_16fe(
        this: *const Self,
        mut I: integral_constant_usize_0,
        mut I_2: integral_constant_usize_1,
        mut I_3: integral_constant_usize_2,
    ) {
        let t_1: internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_b0298 =
            internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_b0298 {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_b0298::call(&raw const t_1);
        let t_2: internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_425fd =
            internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_425fd {
                result: (*this).result,
                I: &raw mut I_2,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            };
        internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_425fd::call(&raw const t_2);
        internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_5b562::call(
            &internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_5b562 {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_fn_9d1d_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_fn_fb3d_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_983dd {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_8872,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c60ca {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_f6058 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_3383,
    pub corpus_value: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_fn_Domain_Value,
    pub corpus_value: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_fn_fb3d,
    pub corpus_value: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_5faa,
    pub corpus_value: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_bool,
    pub corpus_value: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_e38c,
    pub corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_06ff,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_f64,
    pub corpus_value: *const tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_9bb15
{
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_fn_9d1d,
    pub corpus_value: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_b0298 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_4042,
    pub corpus_value: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_aebca
{
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    pub corpus_value: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_ArbitraryImpl_string,
    pub corpus_value: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_1679,
    pub corpus_value: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_3ac6,
    pub corpus_value: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const MapImpl_Lambda_InRangeImpl_i32,
    pub corpus_value: *const tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_dce89 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_11,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_85ef4 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_6,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_81548 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_3,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_b174a {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_7,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_1d30a {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_10,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_cf687 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_4,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c0d18 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_8,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_f7291 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_5,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_0a0f3 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_2,
    pub this_: *const MapImpl_Lambda_8872,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_e86ed {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_2,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_1f1c1 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_2,
    pub this_: *const MapImpl_Lambda_3383,
    pub corpus_value: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_5b562 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_2,
    pub this_: *const MapImpl_Lambda_4042,
    pub corpus_value: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_4534f {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_1,
    pub this_: *const MapImpl_Lambda_8872,
    pub corpus_value: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_89778 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_1,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_2479c {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_1,
    pub this_: *const MapImpl_Lambda_3383,
    pub corpus_value: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_425fd {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_1,
    pub this_: *const MapImpl_Lambda_4042,
    pub corpus_value: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_11a4b {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_12,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_875f3 {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_9,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

impl MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_bool::ValidateCorpusValue(
            &raw mut s,
            get_0_ArbitraryImpl_bool_1094(&raw const (*(*this).this_).inner_),
            get_0_bool_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_f64::ValidateCorpusValue(
            &raw mut s,
            get_0_ArbitraryImpl_f64_1094(&raw const (*(*this).this_).inner_),
            get_0_f64_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_80f1::ValidateCorpusValue(
            &raw mut s,
            get_0_ArbitraryImpl_string_1094(&raw const (*(*this).this_).inner_) as *const ContainerOfImplBase_80f1,
            get_0_string_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_9ab7::ValidateCorpusValue(
            &raw mut s,
            get_0_daad(&raw const (*(*this).this_).inner_),
            get_0_variant_Flag_Flag_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_aebca {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_0_InRangeImpl_i8_1094(&raw const (*(*this).this_).inner_),
            get_0_i8_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_9bb15 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_0_InRangeImpl_i8_1094(&raw const (*(*this).this_).inner_),
            get_0_i8_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_0_c635(&raw const (*(*this).this_).inner_),
            get_0_7dbe((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_0_c635(&raw const (*(*this).this_).inner_),
            get_0_7dbe((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_0_InRangeImpl_i32_1094(&raw const (*(*this).this_).inner_),
            get_0_i32_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c60ca {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_0_3260(&raw const (*(*this).this_).inner_),
            *get_0_59d6((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_e86ed {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_u8::ValidateCorpusValue(
            &raw mut s,
            get_2_ae75(&raw const (*(*this).this_).inner_),
            get_2_025d((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_11a4b {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_bool::ValidateCorpusValue(
            &raw mut s,
            get_12_f33a(&raw const (*(*this).this_).inner_),
            get_12_0558((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_1d30a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_bool::ValidateCorpusValue(
            &raw mut s,
            get_10_8879(&raw const (*(*this).this_).inner_),
            get_10_d1a0((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_89778 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_1_ab47(&raw const (*(*this).this_).inner_),
            *get_1_7298((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_85ef4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_u8::ValidateCorpusValue(
            &raw mut s,
            get_6_da95(&raw const (*(*this).this_).inner_),
            get_6_fbc9((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_dce89 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_11_4729(&raw const (*(*this).this_).inner_),
            *get_11_9edb((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_f7291 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_5_cf17(&raw const (*(*this).this_).inner_),
            *get_5_c81b((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_875f3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_u8::ValidateCorpusValue(
            &raw mut s,
            get_9_2ea2(&raw const (*(*this).this_).inner_),
            get_9_2301((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_cf687 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_4_3452(&raw const (*(*this).this_).inner_),
            *get_4_c576((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_c0d18 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_WasmOpcode::ValidateCorpusValue(
            &raw mut s,
            get_8_2551(&raw const (*(*this).this_).inner_),
            *get_8_62d7((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_81548 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_u8::ValidateCorpusValue(
            &raw mut s,
            get_3_b773(&raw const (*(*this).this_).inner_),
            get_3_1b65((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_e246_ValidateCorpusValue_Lambda_call_c3b0_Lambda_97_b174a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_u8::ValidateCorpusValue(
            &raw mut s,
            get_7_b030(&raw const (*(*this).this_).inner_),
            get_7_e085((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        AggregateOfImpl_NumType_1_7ad2::ValidateCorpusValue(
            &raw mut s,
            get_0_02e6(&raw const (*(*this).this_).inner_),
            get_0_tuple_ElementOfImplCorpusType_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_0a0f3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        MapImpl_Lambda_InRangeImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_2_a49b(&raw const (*(*this).this_).inner_),
            get_2_i32_i32_tuple_i32_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_983dd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_0_e134(&raw const (*(*this).this_).inner_),
            get_0_i32_i32_tuple_i32_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda_97_4534f {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_1_fd32(&raw const (*(*this).this_).inner_),
            get_1_i32_i32_tuple_i32_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_f6058 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        VariantOfImpl_53a7::ValidateCorpusValue(
            &raw mut s,
            get_0_1319(&raw const (*(*this).this_).inner_),
            get_0_e12d((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_2479c {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_SharedFlag::ValidateCorpusValue(
            &raw mut s,
            get_1_6275(&raw const (*(*this).this_).inner_),
            *get_1_f527((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda_97_1f1c1 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_Nullability::ValidateCorpusValue(
            &raw mut s,
            get_2_8a2d(&raw const (*(*this).this_).inner_),
            *get_2_b0b8((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_2, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_2.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_2.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_425fd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_bool::ValidateCorpusValue(
            &raw mut s,
            get_1_5fd1(&raw const (*(*this).this_).inner_),
            get_1_827e((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_b0298 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        VariantOfImpl_fd79::ValidateCorpusValue(
            &raw mut s,
            get_0_7aeb(&raw const (*(*this).this_).inner_),
            get_0_a029((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl internal_MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda_97_5b562 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_bebd::ValidateCorpusValue(
            &raw mut s,
            get_2_fa6f(&raw const (*(*this).this_).inner_),
            get_2_9c2a((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        VariantOfImpl_8c94::ValidateCorpusValue(
            &raw mut s,
            get_0_c0c3(&raw const (*(*this).this_).inner_),
            get_0_d9c5((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_7ef9::ValidateCorpusValue(
            &raw mut s,
            get_0_4475(&raw const (*(*this).this_).inner_) as *const ContainerOfImplBase_7ef9,
            get_0_list_tuple_string_CopyableAny_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_69ee::ValidateCorpusValue(
            &raw mut s,
            get_0_a250(&raw const (*(*this).this_).inner_) as *const ContainerOfImplBase_69ee,
            get_0_list_CopyableAny_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

impl MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_0_Domain_Value_1094(&raw const (*(*this).this_).inner_),
            get_0_CopyableAny_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    string_view { __data_: c"Invalid value for Map()-ed domain".as_ptr(), __size_: 33 },
                );
                t_1.live()
            })
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    pub base: DomainBase_4eac,
    pub mapper_: ArbitraryFloat32_Lambda_277,
    pub inv_mapper_: ArbitraryFloat32_Lambda_279,
    pub inner_: tuple_ArbitraryImpl_u32,
}

impl rt::Destroy for ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32) {
        ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32::dtor(this)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u_26fff(
        this: *mut Self,
        p1: *const Self,
    ) {
        DomainBase_4eac::ctor(this as *mut DomainBase_4eac, p1 as *const DomainBase_4eac);
        tuple_ArbitraryImpl_u32::ctor(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u_db631(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4eac) = DomainBase_4eac::new_DomainBase_4eac_ref(p1 as *mut DomainBase_4eac);
        (*this).inner_ = tuple_ArbitraryImpl_u32::new(&raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_ArbitraryImpl_u32::dtor(&raw mut (*this).inner_);
        DomainBase_4eac::dtor(this as *mut DomainBase_4eac);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c {
    pub base: DomainBase_4325,
    pub mapper_: ArbitrarySimd_Lambda_651,
    pub inv_mapper_: ArbitrarySimd_Lambda_653,
    pub inner_: tuple_471e,
}

impl rt::Destroy for ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl_Lambda_Lambda_6b8c) {
        ReversibleMapImpl_Lambda_Lambda_6b8c::dtor(this)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_6b8c_ref_1d5b1(this: *mut Self, p1: *const Self) {
        DomainBase_4325::ctor(this as *mut DomainBase_4325, p1 as *const DomainBase_4325);
        tuple_471e::__Cr_ctor_tuple_471e_ref_c6f87(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_6b8c_ref_e2d72(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4325) = DomainBase_4325::new_DomainBase_4325_ref(p1 as *mut DomainBase_4325);
        tuple_471e::__Cr_ctor_tuple_471e_ref_027d5(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_471e::dtor(&raw mut (*this).inner_);
        DomainBase_4325::dtor(this as *mut DomainBase_4325);
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitraryFloat32_Lambda_277,
        inv_mapper: ArbitraryFloat32_Lambda_279,
        inner: *mut ArbitraryImpl_u32,
    ) {
        *(this as *mut DomainBase_4eac) = DomainBase_4eac::new();
        (*this).inner_ = tuple_ArbitraryImpl_u32::new_ArbitraryImpl_u32_0(inner);
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ArbitrarySimd_Lambda_651,
        inv_mapper: ArbitrarySimd_Lambda_653,
        inner: *mut AggregateOfImpl_array_i32_4_0_8b08,
    ) {
        *(this as *mut DomainBase_4325) = DomainBase_4325::new();
        tuple_471e::ctor_ec7e(&raw mut (*this).inner_, inner);
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_u32 {
        let mut seed = DomainBase_4eac::MaybeGetRandomSeed(this as *mut DomainBase_4eac, prng);
        if seed.to_bool() {
            return *optional_tuple_u32::__Cr_op_deref_c40ed(&raw mut seed);
        }
        apply_Lambda_79a1(
            &mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_array_i32_4 {
        let mut seed = DomainBase_4325::MaybeGetRandomSeed(this as *mut DomainBase_4325, prng);
        if optional_tuple_array_i32_4::to_bool(&raw const seed) {
            return *optional_tuple_array_i32_4::__Cr_op_deref_ba554(&raw mut seed);
        }
        apply_Lambda_a112(
            &mut ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda { prng: &raw mut prng },
            &raw mut (*this).inner_,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda {
    pub prng: *mut BitGenRef,
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_u32(this: *const Self, inner: *mut ArbitraryImpl_u32) -> tuple_u32 {
        tuple_u32::new_u32_0(ArbitraryImpl_u32::Init(inner, *(*this).prng))
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda {
    #[inline]
    pub unsafe fn call_fecc(this: *const Self, inner: *mut AggregateOfImpl_array_i32_4_0_8b08) -> tuple_array_i32_4 {
        tuple_array_i32_4::new_array_i32_4_0(AggregateOfImpl_array_i32_4_0_8b08::Init(inner, *(*this).prng))
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_1cfb4(ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut tuple_array_i32_4,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_d0e59(ReversibleMapImpl_Lambda_Lambda_6b8c_Mutate_Lambda {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Mutate_Lambda {
    pub this_: *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    pub val: *mut tuple_u32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_Mutate_Lambda {
    pub this_: *mut ReversibleMapImpl_Lambda_Lambda_6b8c,
    pub val: *mut tuple_array_i32_4,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ArbitraryImpl_u32::Mutate(
            get_0_ArbitraryImpl_u32(&raw mut (*(*this).this_).inner_),
            get_0_u32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        AggregateOfImpl_array_i32_4_0_8b08::Mutate(
            get_0_41bb(&raw mut (*(*this).this_).inner_),
            get_0_array_i32_4((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_u32) -> Float32 {
        internal_ApplyIndex_1_Lambda_Lambda_54_44b30(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda { this_: this, v },
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_array_i32_4) -> Simd128 {
        internal_ApplyIndex_1_Lambda_Lambda_54_6a747(ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda {
            this_: this,
            v,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda {
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    pub v: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda {
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_6b8c,
    pub v: *const tuple_array_i32_4,
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Float32 {
        ArbitraryFloat32_Lambda_277::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_u32_u32::GetValue(
                get_0_ArbitraryImpl_u32_1094(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_u32_u32,
                *get_0_u32_1094((*this).v),
            ),
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Simd128 {
        ArbitrarySimd_Lambda_651::call(
            &raw const (*(*this).this_).mapper_,
            AggregateOfImpl_array_i32_4_0_8b08::GetValue(
                get_0_7208(&raw const (*(*this).this_).inner_),
                *get_0_array_i32_4_1094((*this).v),
            ),
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_ArbitraryImpl_u32 {
        MappedPrinter_Lambda_ArbitraryImpl_u32 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: string_view::__Cr_new_41bb1(),
        }
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_a1cf {
        MappedPrinter_Lambda_a1cf {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: string_view::__Cr_new_41bb1(),
        }
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_u32 {
        ParseWithDomainTuple_ArbitraryImpl_u32(&raw const (*this).inner_, obj, 0)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_tuple_array_i32_4 {
        ParseWithDomainTuple_4208(&raw const (*this).inner_, obj, 0)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_u32) {
        SerializeWithDomainTuple_ArbitraryImpl_u32(ret, &raw const (*this).inner_, v);
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_array_i32_4) {
        SerializeWithDomainTuple_bce0(ret, &raw const (*this).inner_, v);
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_u32) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_6c6c8(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        _result.forget();
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_array_i32_4) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_70a3e(ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    pub corpus_value: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_6b8c,
    pub corpus_value: *const tuple_array_i32_4,
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(&ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value });
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, mut I: integral_constant_usize_0) {
        ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::call(
            &ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda
{
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    pub corpus_value: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    pub result: *mut Status,
    pub I: *mut integral_constant_usize_0,
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_6b8c,
    pub corpus_value: *const tuple_array_i32_4,
}

impl
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda
{
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_u32::ValidateCorpusValue(
            &raw mut s,
            get_0_ArbitraryImpl_u32_1094(&raw const (*(*this).this_).inner_),
            get_0_u32_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        if !Status::ok(&raw const s) {
            {
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4((*this).result, {
                    Prefix(
                        t_1.p(),
                        &raw const s,
                        string_view { __data_: c"Invalid value for ReversibleMap()-ed domain".as_ptr(), __size_: 43 },
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        AggregateOfImpl_array_i32_4_0_8b08::ValidateCorpusValue(
            &raw mut s,
            get_0_7208(&raw const (*(*this).this_).inner_),
            get_0_array_i32_4_1094((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        if !Status::ok(&raw const s) {
            {
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4((*this).result, {
                    Prefix(
                        t_1.p(),
                        &raw const s,
                        string_view { __data_: c"Invalid value for ReversibleMap()-ed domain".as_ptr(), __size_: 43 },
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: Float32) -> optional_tuple_u32 {
        let mut inner_v = invoke_Lambda_ref_Float32_ref(&raw const (*this).inv_mapper_, v);
        if !inner_v.base.base.base.base.base.has_value() {
            return optional_tuple_u32::new(nullopt);
        }
        internal_ApplyIndex_1_Lambda_Lambda_54_4e867(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda {
                this_: this,
                inner_v: &raw mut inner_v,
            },
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: Simd128) -> optional_tuple_array_i32_4 {
        let mut inner_v = invoke_Lambda_ref_Simd128_ref(&raw const (*this).inv_mapper_, v);
        if !__optional_storage_base_tuple_array_i32_4::has_value(&raw const inner_v.base.base.base.base.base) {
            return optional_tuple_array_i32_4::new(nullopt);
        }
        internal_ApplyIndex_1_Lambda_Lambda_54_18f9c(ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda {
            this_: this,
            inner_v: &raw mut inner_v,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda {
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    pub inner_v: *mut optional_tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda {
    pub this_: *const ReversibleMapImpl_Lambda_Lambda_6b8c,
    pub inner_v: *mut optional_tuple_array_i32_4,
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_u32 {
        let mut inner_corpus_vals =
            tuple_optional_u32::new_optional_u32_0(DomainBase_ArbitraryImpl_u32_u32::FromValue(
                get_0_ArbitraryImpl_u32_1094(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_u32_u32,
                *get_0_u32(optional_tuple_u32::__Cr_op_deref_c40ed((*this).inner_v)),
            ));
        let has_nullopt: bool = !(*get_0_optional_u32(&raw mut inner_corpus_vals)).base.base.base.base.base.has_value();
        if has_nullopt {
            return optional_tuple_u32::new(nullopt);
        }
        optional_tuple_u32::new_tuple_u32_0(tuple_u32::new_u32_0(*optional_u32::__Cr_op_deref_d5339(
            get_0_optional_u32(&raw mut inner_corpus_vals),
        )))
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> optional_tuple_array_i32_4 {
        let mut inner_corpus_vals =
            tuple_optional_array_i32_4::new_optional_array_i32_4_0(&mut AggregateOfImpl_array_i32_4_0_8b08::FromValue(
                get_0_7208(&raw const (*(*this).this_).inner_),
                *get_0_array_i32_4(optional_tuple_array_i32_4::__Cr_op_deref_ba554((*this).inner_v)),
            ));
        let has_nullopt: bool = !__optional_storage_base_array_i32_4::has_value(
            &raw const (*get_0_optional_array_i32_4(&raw mut inner_corpus_vals)).base.base.base.base.base,
        );
        if has_nullopt {
            return optional_tuple_array_i32_4::new(nullopt);
        }
        optional_tuple_array_i32_4::new_tuple_array_i32_4_0(tuple_array_i32_4::new_array_i32_4_0(
            *optional_array_i32_4::__Cr_op_deref_ff508(get_0_optional_array_i32_4(&raw mut inner_corpus_vals)),
        ))
    }
}

pub unsafe fn NamedMap_Lambda_1ce7(
    ret: *mut MapImpl_Lambda_e38c,
    name: string_view,
    mapper: ConstructorOf_ValType_789e_Lambda,
    inner: *mut AggregateOfImpl_NumType_1_7ad2,
) {
    {
        rt::large_temp!(t_1, AggregateOfImpl_NumType_1_7ad2);
        MapImpl_Lambda_e38c::ctor_string_view(ret, name, mapper, {
            AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_f6408(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn NamedMap_Lambda_9382(
    ret: *mut MapImpl_Lambda_8872,
    name: string_view,
    mapper: ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    inner: *mut InRangeImpl_i32,
    inner_4: *mut InRangeImpl_i32,
    inner_5: *mut MapImpl_Lambda_InRangeImpl_i32,
) {
    {
        rt::large_temp!(t_1, InRangeImpl_i32);
        rt::large_temp!(t_2, InRangeImpl_i32);
        rt::large_temp!(t_3, MapImpl_Lambda_InRangeImpl_i32);
        MapImpl_Lambda_8872::ctor_string_view(
            ret,
            name,
            mapper,
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
                t_1.live()
            },
            {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), inner_4);
                t_2.live()
            },
            {
                MapImpl_Lambda_InRangeImpl_i32::internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_48ab3(
                    t_3.p(),
                    inner_5,
                );
                t_3.live()
            },
        );
    }
}

pub unsafe fn NamedMap_Lambda_6c1e(
    ret: *mut MapImpl_Lambda_3383,
    name: string_view,
    mapper: ConstructorOf_RefType_d3ff_Lambda,
    inner: *mut VariantOfImpl_53a7,
    inner_4: *mut ElementOfImpl_SharedFlag,
    inner_5: *mut ElementOfImpl_Nullability,
) {
    {
        rt::large_temp!(t_1, VariantOfImpl_53a7);
        rt::temp!(t_2, ElementOfImpl_SharedFlag);
        rt::temp!(t_3, ElementOfImpl_Nullability);
        MapImpl_Lambda_3383::ctor_string_view(
            ret,
            name,
            mapper,
            {
                VariantOfImpl_53a7::internal_ctor_VariantOfImpl_53a7_ref_32012(t_1.p(), inner);
                t_1.live()
            },
            {
                *t_2.p() = ElementOfImpl_SharedFlag::new(inner_4);
                t_2.live()
            },
            {
                *t_3.p() = ElementOfImpl_Nullability::new(inner_5);
                t_3.live()
            },
        );
    }
}

pub unsafe fn NamedMap_Lambda_f65c(
    ret: *mut MapImpl_Lambda_4042,
    name: string_view,
    mapper: ConstructorOf_SubType_ccc0_Lambda,
    inner: *mut VariantOfImpl_fd79,
    inner_4: *mut ArbitraryImpl_bool,
    inner_5: *mut OneOfImpl_bebd,
) {
    {
        rt::large_temp!(t_1, VariantOfImpl_fd79);
        rt::temp!(t_3, ArbitraryImpl_bool);
        rt::large_temp!(t_2, OneOfImpl_bebd);
        MapImpl_Lambda_4042::ctor_string_view(
            ret,
            name,
            mapper,
            {
                VariantOfImpl_fd79::internal_ctor_VariantOfImpl_fd79_ref_42042(t_1.p(), inner);
                t_1.live()
            },
            {
                *t_3.p() = ArbitraryImpl_bool::new(inner_4);
                t_3.live()
            },
            {
                OneOfImpl_bebd::internal_ctor_OneOfImpl_bebd_ref_5875b(t_2.p(), inner_5);
                t_2.live()
            },
        );
    }
}

pub unsafe fn NamedMap_Lambda_4846(
    ret: *mut MapImpl_Lambda_5faa,
    name: string_view,
    mapper: ConstructorOf_ValType_d1cd_Lambda,
    inner: *mut VariantOfImpl_8c94,
) {
    {
        rt::large_temp!(t_1, VariantOfImpl_8c94);
        MapImpl_Lambda_5faa::ctor_string_view(ret, name, mapper, {
            VariantOfImpl_8c94::internal_ctor_VariantOfImpl_8c94_ref_2c6f5(t_1.p(), inner);
            t_1.live()
        });
    }
}
