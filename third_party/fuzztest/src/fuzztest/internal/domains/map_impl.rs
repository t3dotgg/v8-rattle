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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_85709, __Cr___optional_move_base_2a4f5,
    __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_0cf0,
    __optional_move_base_1756, __optional_move_base_2b07, __optional_move_base_tuple_array_i32_4_1,
    __optional_move_base_tuple_i32_i32_tuple_i32_1, __optional_storage_base_array_i32_4,
    __optional_storage_base_tuple_array_i32_4, optional_581d, optional_720b, optional_a48c, optional_array_i32_4,
    optional_f4fa, optional_tuple_CopyableAny, optional_tuple_bool, optional_tuple_f64, optional_tuple_i32,
    optional_tuple_i8, optional_tuple_list_CopyableAny, optional_tuple_string, optional_tuple_u32,
    optional_tuple_variant_Flag_Flag,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::{__Cr_vector_Value_e452e, __Cr_vector_a38e9, vector_JsType};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::json::value::Value;
use crate::lib::list::{list_CopyableAny, list_tuple_string_CopyableAny};
use crate::lib::map::map_string_Value;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::tuple::{
    __Cr_get_T_1086_a7505, __Cr_get_T_1094_2d401, __Cr_tuple_39ed7, __Cr_tuple_5e5fd,
    apply_Lambda_ref_tuple_InRangeImpl_i8_ref_1370, apply_Lambda_ref_tuple_dfb1_ref_1370, tuple_0e87, tuple_1b51,
    tuple_6925, tuple_7caf, tuple_InRangeImpl_i32_64c0, tuple_array_i32_4, tuple_cefd, tuple_d73d, tuple_f5b0,
    tuple_i32_i32_tuple_i32,
};
use crate::lib::variant::{
    __Cr_variant_38731, __variant_detail___union_39f7b, variant_00fe, variant_ElementOfImplCorpusType_u32,
    variant_ExitCodeT_SignalT, variant_FunctionType_a37b, variant_i8_ElementOfImplCorpusType,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::objects::js_break_iterator::JSV8BreakIterator_New_Type;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::Nullability;
use crate::test_::unittests::copies::lib::__functional::invoke::{
    invoke_Lambda_ref_Float32_ref, invoke_Lambda_ref_Simd128_ref,
};
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_InRangeImpl_i32_ref_Lambda_ref_tuple_InRangeImpl_i32_ref_1370_90d58, __tuple_impl_5c39,
    __tuple_impl_69ad, __tuple_impl_8225, __tuple_impl_ce5d, __tuple_impl_ce81, __tuple_impl_f1ee, apply_Lambda_046c,
    apply_Lambda_375b, apply_Lambda_518c, apply_Lambda_54e5, apply_Lambda_79a1, apply_Lambda_8563, apply_Lambda_908b,
    apply_Lambda_9472, apply_Lambda_9bf6, apply_Lambda_a112, apply_Lambda_ae9c, apply_Lambda_b2a3, apply_Lambda_dc5b,
    apply_Lambda_e49a, apply_Lambda_tuple_Domain_Value_ref, get_0_1319, get_0_28c0, get_0_3260, get_0_3473, get_0_59d6,
    get_0_70ce, get_0_7aeb, get_0_a029, get_0_abab, get_0_db84, get_0_e12d, get_0_e134, get_0_e3d8, get_0_fc86,
    get_0_i32_i32_tuple_i32, get_0_i32_i32_tuple_i32_1094, get_10_8198, get_10_8879, get_10_b0ac, get_10_d1a0,
    get_11_4729, get_11_4c07, get_11_9edb, get_11_b5d8, get_12_0558, get_12_6053, get_12_8061, get_12_f33a, get_1_38fe,
    get_1_5fd1, get_1_6275, get_1_698f, get_1_7298, get_1_827e, get_1_8e83, get_1_9dfb, get_1_a8ed, get_1_ab47,
    get_1_e8c6, get_1_efae, get_1_f527, get_1_fd32, get_1_i32_i32_tuple_i32, get_1_i32_i32_tuple_i32_1094, get_2_025d,
    get_2_3947, get_2_477f, get_2_6d11, get_2_6ddf, get_2_7c2a, get_2_8a2d, get_2_9c2a, get_2_a0d0, get_2_a49b,
    get_2_ae75, get_2_b0b8, get_2_ba36, get_2_fa6f, get_2_i32_i32_tuple_i32, get_2_i32_i32_tuple_i32_1094, get_3_1b65,
    get_3_1d8a, get_3_5b7e, get_3_b773, get_4_178a, get_4_3452, get_4_45c5, get_4_c576, get_5_8fcf, get_5_c81b,
    get_5_c932, get_5_cf17, get_6_07f0, get_6_d5c4, get_6_da95, get_6_fbc9, get_7_b030, get_7_dab4, get_7_e085,
    get_7_f802, get_8_2551, get_8_62d7, get_8_8028, get_8_8c27, get_9_2301, get_9_2ea2, get_9_c19e, get_9_c320,
};
use crate::test_::unittests::copies::lib::variant::variant_09ab;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_WasmOpcode;
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitive_Lambda;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytes_Lambda, ArbitraryFlags_Lambda_54};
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
    internal_no_adl_ConstructorOf_Lambda_1075_bcd37, internal_no_adl_ConstructorOf_Lambda_1075_c851b,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_22b7, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_array_i32_4_0_8b08,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase_69ee, ContainerOfImplBase_7ef9, ContainerOfImplBase_80f1,
    SequenceContainerOfImplBase_727b, SequenceContainerOfImplBase_b9c3,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_0266, DomainBase_0b2a, DomainBase_1879, DomainBase_1a5a, DomainBase_2914, DomainBase_2aef,
    DomainBase_4325, DomainBase_477f, DomainBase_4eac, DomainBase_6998, DomainBase_7676, DomainBase_8c57,
    DomainBase_8c62, DomainBase_8d27, DomainBase_97b8, DomainBase_9dba, DomainBase_ArbitraryImpl_bool_bool,
    DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_u32_u32, DomainBase_InRangeImpl_i32_i32,
    DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u8_u8, DomainBase_b413, DomainBase_b566, DomainBase_dafb,
    DomainBase_dcb6,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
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
    internal_ApplyIndex_1_Lambda_Lambda_54_2b3eb, internal_ApplyIndex_1_Lambda_Lambda_54_3195a,
    internal_ApplyIndex_1_Lambda_Lambda_54_349bd, internal_ApplyIndex_1_Lambda_Lambda_54_3c120,
    internal_ApplyIndex_1_Lambda_Lambda_54_3ec85, internal_ApplyIndex_1_Lambda_Lambda_54_44b30,
    internal_ApplyIndex_1_Lambda_Lambda_54_4e867, internal_ApplyIndex_1_Lambda_Lambda_54_588df,
    internal_ApplyIndex_1_Lambda_Lambda_54_66281, internal_ApplyIndex_1_Lambda_Lambda_54_6a747,
    internal_ApplyIndex_1_Lambda_Lambda_54_6c6c8, internal_ApplyIndex_1_Lambda_Lambda_54_70a3e,
    internal_ApplyIndex_1_Lambda_Lambda_54_7665b, internal_ApplyIndex_1_Lambda_Lambda_54_76ab7,
    internal_ApplyIndex_1_Lambda_Lambda_54_8a593, internal_ApplyIndex_1_Lambda_Lambda_54_8c951,
    internal_ApplyIndex_1_Lambda_Lambda_54_8cac0, internal_ApplyIndex_1_Lambda_Lambda_54_95ef2,
    internal_ApplyIndex_1_Lambda_Lambda_54_9a254, internal_ApplyIndex_1_Lambda_Lambda_54_9f804,
    internal_ApplyIndex_1_Lambda_Lambda_54_a4062, internal_ApplyIndex_1_Lambda_Lambda_54_a42b2,
    internal_ApplyIndex_1_Lambda_Lambda_54_a45cd, internal_ApplyIndex_1_Lambda_Lambda_54_aae58,
    internal_ApplyIndex_1_Lambda_Lambda_54_b6eab, internal_ApplyIndex_1_Lambda_Lambda_54_c700f,
    internal_ApplyIndex_1_Lambda_Lambda_54_c7bec, internal_ApplyIndex_1_Lambda_Lambda_54_d0e59,
    internal_ApplyIndex_1_Lambda_Lambda_54_de445, internal_ApplyIndex_1_Lambda_Lambda_54_e33e9,
    internal_ApplyIndex_1_Lambda_Lambda_54_e35a8, internal_ApplyIndex_1_Lambda_Lambda_54_f6282,
    internal_ApplyIndex_1_Lambda_Lambda_54_f8f07, internal_ApplyIndex_1_Lambda_Lambda_54_fd730,
    internal_ApplyIndex_1_Lambda_Lambda_54_ff0af, internal_ApplyIndex_3_Lambda_Lambda_54_0c06b,
    internal_ApplyIndex_3_Lambda_Lambda_54_1e3ef, internal_ApplyIndex_3_Lambda_Lambda_54_28bf5,
    internal_ApplyIndex_3_Lambda_Lambda_54_3a0ca, internal_ApplyIndex_3_Lambda_Lambda_54_5bc41,
    internal_ApplyIndex_3_Lambda_Lambda_54_7b7d7, internal_ApplyIndex_3_Lambda_Lambda_54_bf2cc,
    internal_ApplyIndex_3_Lambda_Lambda_54_c238c, internal_ApplyIndex_3_Lambda_Lambda_54_e294d,
    internal_ApplyIndex_Lambda_54_0a62d, internal_ApplyIndex_Lambda_54_4e9a7, internal_ApplyIndex_Lambda_54_4f0ad,
    internal_ApplyIndex_Lambda_54_dd693,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    MappedPrinter_Lambda_6af3, internal_MappedPrinter_39d97, internal_MappedPrinter_895f1,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_1f82f<Mapper, Inner0, T, U, V = __Cr_vector_a38e9<T, allocator<T>>> {
    pub base: DomainBase<
        internal_MapImpl_1f82f<Mapper, Inner0, T, U, V>,
        T,
        __Cr_tuple_39ed7<U>,
        __Cr_vector_a38e9<__Cr_tuple_39ed7<U>, allocator<__Cr_tuple_39ed7<U>>>,
        V,
    >,
    pub mapper_: Mapper,
    pub inner_: __Cr_tuple_39ed7<Inner0>,
    pub map_function_name_: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImpl_Lambda_ArbitraryImpl_bool =
    internal_MapImpl_1f82f<ArbitraryJsonPrimitive_Lambda<bool>, ArbitraryImpl_bool, Value, bool>;

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_bool) {
        MapImpl_Lambda_ArbitraryImpl_bool::internal_dtor_41c84(this)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_bool_ref_3ae06(this: *mut Self, p1: *const Self) {
        DomainBase_2914::domain_implementor_ctor_T_b3f77(this as *mut DomainBase_2914, p1 as *const DomainBase_2914);
        __Cr_tuple_39ed7::<ArbitraryImpl_bool>::ctor_tuple_ArbitraryImpl_bool_ref(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_bool_ref_32340(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_2914) = DomainBase_2914::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_2914);
        (*this).inner_ =
            __Cr_tuple_39ed7::<ArbitraryImpl_bool>::new_tuple_ArbitraryImpl_bool_ref(&raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_41c84(this: *mut Self) {
        __Cr_tuple_39ed7::<ArbitraryImpl_bool>::__Cr_dtor_9a457(&raw mut (*this).inner_);
        DomainBase_2914::domain_implementor_dtor_7f76b(this as *mut DomainBase_2914);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_ArbitraryImpl_bool(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_Lambda<bool>,
        inner: *mut ArbitraryImpl_bool,
    ) {
        *(this as *mut DomainBase_2914) = DomainBase_2914::domain_implementor_new_0b293();
        (*this).inner_ = __Cr_tuple_39ed7::<ArbitraryImpl_bool>::new_ArbitraryImpl_bool_0(inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_7b2c3(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<bool> {
        let mut seed =
            DomainBase_2914::domain_implementor_MaybeGetRandomSeed_BitGenRef_31060(this as *mut DomainBase_2914, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_bool::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_ae9c(
            &mut MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_bool_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<bool>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_bool_ref(ret: *mut Value, this: *const Self, v: *const __Cr_tuple_39ed7<bool>) {
        internal_ApplyIndex_1_Lambda_Lambda_54_76ab7(
            ret,
            MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_fc5e9(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_bool {
        ParseWithDomainTuple_ArbitraryImpl_bool(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_bool_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<bool>,
    ) {
        SerializeWithDomainTuple_ArbitraryImpl_bool(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_bool_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<bool>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_9f804(MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_ArbitraryImpl_f64 =
    internal_MapImpl_1f82f<ArbitraryJsonPrimitive_Lambda<f64>, ArbitraryImpl_f64, Value, f64>;

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_f64) {
        MapImpl_Lambda_ArbitraryImpl_f64::internal_dtor_7f9bd(this)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_f64_ref_5a1ac(this: *mut Self, p1: *const Self) {
        DomainBase_0b2a::domain_implementor_ctor_T_b3f77(this as *mut DomainBase_0b2a, p1 as *const DomainBase_0b2a);
        __Cr_tuple_39ed7::<ArbitraryImpl_f64>::ctor_tuple_ArbitraryImpl_f64_ref(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_f64_ref_cef40(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_0b2a) = DomainBase_0b2a::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_0b2a);
        (*this).inner_ = __Cr_tuple_39ed7::<ArbitraryImpl_f64>::new_tuple_ArbitraryImpl_f64_ref(&raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_7f9bd(this: *mut Self) {
        __Cr_tuple_39ed7::<ArbitraryImpl_f64>::__Cr_dtor_08ea2(&raw mut (*this).inner_);
        DomainBase_0b2a::domain_implementor_dtor_7f76b(this as *mut DomainBase_0b2a);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_ArbitraryImpl_f64(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_Lambda<f64>,
        inner: *mut ArbitraryImpl_f64,
    ) {
        *(this as *mut DomainBase_0b2a) = DomainBase_0b2a::domain_implementor_new_a0f27();
        (*this).inner_ = __Cr_tuple_39ed7::<ArbitraryImpl_f64>::new_ArbitraryImpl_f64_0(inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_b034c(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<f64> {
        let mut seed =
            DomainBase_0b2a::domain_implementor_MaybeGetRandomSeed_BitGenRef_34e62(this as *mut DomainBase_0b2a, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_f64::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_8563(
            &mut MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_f64_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<f64>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_f64_ref(ret: *mut Value, this: *const Self, v: *const __Cr_tuple_39ed7<f64>) {
        internal_ApplyIndex_1_Lambda_Lambda_54_ff0af(
            ret,
            MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_ebeb4(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_f64 {
        ParseWithDomainTuple_ArbitraryImpl_f64(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_f64_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<f64>,
    ) {
        SerializeWithDomainTuple_ArbitraryImpl_f64(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_f64_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<f64>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_3ec85(MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_ArbitraryImpl_string = internal_MapImpl_1f82f<
    ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
    ArbitraryImpl_string,
    Value,
    basic_string<i8>,
>;

impl rt::Destroy for MapImpl_Lambda_ArbitraryImpl_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_ArbitraryImpl_string) {
        MapImpl_Lambda_ArbitraryImpl_string::internal_dtor_4163d(this)
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_string_ref_5b312(this: *mut Self, p1: *const Self) {
        DomainBase_1879::ctor_DomainBase_1879_ref(this as *mut DomainBase_1879, p1 as *const DomainBase_1879);
        __Cr_tuple_39ed7::<ArbitraryImpl_string>::__Cr_ctor_tuple_ArbitraryImpl_string_ref_765fb(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_ArbitraryImpl_string_ref_2ddaa(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1879) = DomainBase_1879::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_1879);
        __Cr_tuple_39ed7::<ArbitraryImpl_string>::__Cr_ctor_tuple_ArbitraryImpl_string_ref_85015(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_4163d(this: *mut Self) {
        __Cr_tuple_39ed7::<ArbitraryImpl_string>::__Cr_dtor_3d932(&raw mut (*this).inner_);
        DomainBase_1879::domain_implementor_dtor_91d93(this as *mut DomainBase_1879);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_ArbitraryImpl_string(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
        inner: *mut ArbitraryImpl_string,
    ) {
        *(this as *mut DomainBase_1879) = DomainBase_1879::domain_implementor_new_74091();
        __Cr_tuple_39ed7::<ArbitraryImpl_string>::ctor_ArbitraryImpl_string_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_203d3(
        ret: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(optional_tuple_string);
            DomainBase_1879::domain_implementor_MaybeGetRandomSeed_BitGenRef_b1d8a(
                &raw mut seed,
                this as *mut DomainBase_1879,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_string::__Cr_to_bool_const_a5a8d(&raw const seed) {
                __Cr_tuple_39ed7::<basic_string<i8>>::__Cr_ctor_tuple_string_ref_07300(
                    ret,
                    optional_tuple_string::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_9472(
            ret,
            &mut MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        );
    }

    #[inline]
    pub unsafe fn Mutate_tuple_string_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<basic_string<i8>>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_string_ref(
        ret: *mut Value,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_b6eab(
            ret,
            MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_e1f28(
        ret: *mut optional_tuple_string,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainTuple_ArbitraryImpl_string(ret, &raw const (*this).inner_, obj, 0);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_string_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        SerializeWithDomainTuple_ArbitraryImpl_string(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_string_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_7665b(MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_1679 =
    internal_MapImpl_1f82f<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7, Flags<i32>, variant_ExitCodeT_SignalT>;

impl rt::Destroy for MapImpl_Lambda_1679 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_1679) { MapImpl_Lambda_1679::internal_dtor_c3f61(this) }
}

impl MapImpl_Lambda_1679 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_1679_ref_fb030(this: *mut Self, p1: *const Self) {
        DomainBase_8c57::ctor_DomainBase_8c57_ref(this as *mut DomainBase_8c57, p1 as *const DomainBase_8c57);
        __Cr_tuple_39ed7::<OneOfImpl_9ab7>::__Cr_ctor_tuple_993b_ref_f56b8(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_1679_ref_e77ab(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8c57) = DomainBase_8c57::domain_implementor_new_T_f0445(p1 as *mut DomainBase_8c57);
        __Cr_tuple_39ed7::<OneOfImpl_9ab7>::__Cr_ctor_tuple_993b_ref_c441b(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_c3f61(this: *mut Self) {
        __Cr_tuple_39ed7::<OneOfImpl_9ab7>::__Cr_dtor_8366f(&raw mut (*this).inner_);
        DomainBase_8c57::domain_implementor_dtor_89eea(this as *mut DomainBase_8c57);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_OneOfImpl_9ab7(
        this: *mut Self,
        mapper: ArbitraryFlags_Lambda_54,
        inner: *mut OneOfImpl_9ab7,
    ) {
        *(this as *mut DomainBase_8c57) = DomainBase_8c57::domain_implementor_new_30422();
        __Cr_tuple_39ed7::<OneOfImpl_9ab7>::ctor_3eb3(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_95726(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> __Cr_tuple_39ed7<variant_ExitCodeT_SignalT> {
        let mut seed =
            DomainBase_8c57::domain_implementor_MaybeGetRandomSeed_BitGenRef_e1773(this as *mut DomainBase_8c57, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_variant_Flag_Flag::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_9bf6(
            &mut internal_MapImpl_Init_Lambda_57_9959f::<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_variant_Flag_Flag_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_variant_Flag_Flag_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    ) -> Flags<i32> {
        internal_ApplyIndex_1_Lambda_Lambda_54_245aa(MapImpl_Lambda_1679_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_ce34d(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_variant_Flag_Flag {
        ParseWithDomainTuple_d299(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_variant_Flag_Flag_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    ) {
        SerializeWithDomainTuple_b2cb(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_variant_Flag_Flag_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_070fe(MapImpl_Lambda_1679_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type internal_MapImpl_Lambda_InRangeImpl_i8_69b67 =
    internal_MapImpl_1f82f<ArbitraryBytes_Lambda<u8>, InRangeImpl<i8>, u8, i8, vector_JsType>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_ff510 =
    internal_MapImpl_1f82f<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>, u16, i8>;

impl rt::Destroy for internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MapImpl_Lambda_InRangeImpl_i8_69b67) {
        internal_MapImpl_Lambda_InRangeImpl_i8_69b67::internal_dtor_e1b3d(this)
    }
}

impl rt::Destroy for internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_MapImpl_Lambda_InRangeImpl_i8_ff510) {
        internal_MapImpl_Lambda_InRangeImpl_i8_ff510::internal_dtor_893f5(this)
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_69b67 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_9b115(this: *mut Self, p1: *const Self) {
        DomainBase_97b8::domain_implementor_ctor_T_dac51(this as *mut DomainBase_97b8, p1 as *const DomainBase_97b8);
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_ctor_tuple_InRangeImpl_i8_ref_6d0bf(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_be131(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_97b8) = DomainBase_97b8::domain_implementor_new_T_530b5(p1 as *mut DomainBase_97b8);
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_ctor_tuple_InRangeImpl_i8_ref_6411f(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_e1b3d(this: *mut Self) {
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_dtor_e8611(&raw mut (*this).inner_);
        DomainBase_97b8::domain_implementor_dtor_e3551(this as *mut DomainBase_97b8);
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_InRangeImpl_i8_f2b25(
        this: *mut Self,
        mapper: ArbitraryBytes_Lambda<u8>,
        inner: *mut InRangeImpl<i8>,
    ) {
        *(this as *mut DomainBase_97b8) = DomainBase_97b8::domain_implementor_new_a0f00();
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::ctor_InRangeImpl_i8_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_402e3(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<i8> {
        let mut seed =
            DomainBase_97b8::domain_implementor_MaybeGetRandomSeed_BitGenRef_9950b(this as *mut DomainBase_97b8, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_i8::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_ref_tuple_InRangeImpl_i8_ref_1370::<u8>(
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_7e9ad {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn internal_GetValue_tuple_i8_ref_const_da7f8(this: *const Self, v: *const __Cr_tuple_39ed7<i8>) -> u8 {
        internal_ApplyIndex_1_Lambda_Lambda_54_9a254(internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_ff510 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_8fd4b(this: *mut Self, p1: *const Self) {
        DomainBase_2aef::domain_implementor_ctor_T_c3efd(this as *mut DomainBase_2aef, p1 as *const DomainBase_2aef);
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_ctor_tuple_InRangeImpl_i8_ref_6d0bf(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i8_ref_b0f9d(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_2aef) = DomainBase_2aef::domain_implementor_new_T_736f9(p1 as *mut DomainBase_2aef);
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_ctor_tuple_InRangeImpl_i8_ref_6411f(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_893f5(this: *mut Self) {
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::__Cr_dtor_e8611(&raw mut (*this).inner_);
        DomainBase_2aef::domain_implementor_dtor_971dd(this as *mut DomainBase_2aef);
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_InRangeImpl_i8_3da47(
        this: *mut Self,
        mapper: ArbitraryBytes_Lambda<u16>,
        inner: *mut InRangeImpl<i8>,
    ) {
        *(this as *mut DomainBase_2aef) = DomainBase_2aef::domain_implementor_new_610c9();
        __Cr_tuple_39ed7::<InRangeImpl<i8>>::ctor_InRangeImpl_i8_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_7ef36(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<i8> {
        let mut seed =
            DomainBase_2aef::domain_implementor_MaybeGetRandomSeed_BitGenRef_78572(this as *mut DomainBase_2aef, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_i8::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_ref_tuple_InRangeImpl_i8_ref_1370::<u16>(
            &mut internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_27c4a {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn internal_GetValue_tuple_i8_ref_const_339c3(this: *const Self, v: *const __Cr_tuple_39ed7<i8>) -> u16 {
        internal_ApplyIndex_1_Lambda_Lambda_54_1b56d(internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }
}

pub type MapImpl_Lambda_06ff = internal_MapImpl_1f82f<
    ArbitraryBytes_Lambda<u8>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u8,
    variant_i8_ElementOfImplCorpusType,
    vector_JsType,
>;

pub type MapImpl_Lambda_3ac6 = internal_MapImpl_1f82f<
    ArbitraryBytes_Lambda<u16>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u16,
    variant_i8_ElementOfImplCorpusType,
>;

impl rt::Destroy for MapImpl_Lambda_06ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_06ff) { MapImpl_Lambda_06ff::internal_dtor_1cbe9(this) }
}

impl rt::Destroy for MapImpl_Lambda_3ac6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_3ac6) { MapImpl_Lambda_3ac6::internal_dtor_3e604(this) }
}

impl MapImpl_Lambda_06ff {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_06ff_ref_4b329(this: *mut Self, p1: *const Self) {
        DomainBase_8c62::domain_implementor_ctor_T_dac51(this as *mut DomainBase_8c62, p1 as *const DomainBase_8c62);
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_ctor_tuple_dfb1_ref_def31(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_06ff_ref_a0542(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_8c62) = DomainBase_8c62::domain_implementor_new_T_530b5(p1 as *mut DomainBase_8c62);
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_ctor_tuple_dfb1_ref_afc79(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_1cbe9(this: *mut Self) {
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_dtor_1c652(&raw mut (*this).inner_);
        DomainBase_8c62::domain_implementor_dtor_e3551(this as *mut DomainBase_8c62);
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i_75312(
        this: *mut Self,
        mapper: ArbitraryBytes_Lambda<u8>,
        inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    ) {
        *(this as *mut DomainBase_8c62) = DomainBase_8c62::domain_implementor_new_8386a();
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::ctor_0539(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_ff75d(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
        let mut seed =
            DomainBase_8c62::domain_implementor_MaybeGetRandomSeed_BitGenRef_65ed2(this as *mut DomainBase_8c62, prng);
        if optional_f4fa::__Cr_to_bool_const_f2ef7(&raw const seed) {
            return *optional_f4fa::__Cr_op_deref_6b635(&raw mut seed);
        }
        apply_Lambda_ref_tuple_dfb1_ref_1370::<u8>(
            &mut MapImpl_Lambda_06ff_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn internal_GetValue_tuple_e895_ref_const_3e374(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) -> u8 {
        internal_ApplyIndex_1_Lambda_Lambda_54_349bd(MapImpl_Lambda_06ff_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }
}

impl MapImpl_Lambda_3ac6 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3ac6_ref_d82d2(this: *mut Self, p1: *const Self) {
        DomainBase_7676::domain_implementor_ctor_T_c3efd(this as *mut DomainBase_7676, p1 as *const DomainBase_7676);
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_ctor_tuple_dfb1_ref_def31(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3ac6_ref_2a47f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_7676) = DomainBase_7676::domain_implementor_new_T_736f9(p1 as *mut DomainBase_7676);
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_ctor_tuple_dfb1_ref_afc79(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_3e604(this: *mut Self) {
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::__Cr_dtor_1c652(&raw mut (*this).inner_);
        DomainBase_7676::domain_implementor_dtor_971dd(this as *mut DomainBase_7676);
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i_4e5cb(
        this: *mut Self,
        mapper: ArbitraryBytes_Lambda<u16>,
        inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    ) {
        *(this as *mut DomainBase_7676) = DomainBase_7676::domain_implementor_new_1ee10();
        __Cr_tuple_39ed7::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::ctor_0539(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_6c538(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
        let mut seed =
            DomainBase_7676::domain_implementor_MaybeGetRandomSeed_BitGenRef_1ef8d(this as *mut DomainBase_7676, prng);
        if optional_f4fa::__Cr_to_bool_const_f2ef7(&raw const seed) {
            return *optional_f4fa::__Cr_op_deref_6b635(&raw mut seed);
        }
        apply_Lambda_ref_tuple_dfb1_ref_1370::<u16>(
            &mut MapImpl_Lambda_3ac6_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn internal_GetValue_tuple_e895_ref_const_7290e(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) -> u16 {
        internal_ApplyIndex_1_Lambda_Lambda_54_2772d(MapImpl_Lambda_3ac6_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }
}

pub type MapImpl_Lambda_InRangeImpl_i32 =
    internal_MapImpl_1f82f<ArbitraryBinopStructure_Lambda, InRangeImpl<i32>, bool, i32, vector_bool>;

impl rt::Destroy for MapImpl_Lambda_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_InRangeImpl_i32) {
        MapImpl_Lambda_InRangeImpl_i32::internal_dtor_77d59(this)
    }
}

impl MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_09e16(this: *mut Self, p1: *const Self) {
        DomainBase_dcb6::ctor_DomainBase_dcb6_ref(this as *mut DomainBase_dcb6, p1 as *const DomainBase_dcb6);
        __Cr_tuple_39ed7::<InRangeImpl<i32>>::__Cr_ctor_tuple_InRangeImpl_i32_ref_0371a(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_InRangeImpl_i32_ref_48ab3(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_dcb6) = DomainBase_dcb6::domain_implementor_new_T_7ef37(p1 as *mut DomainBase_dcb6);
        __Cr_tuple_39ed7::<InRangeImpl<i32>>::__Cr_ctor_tuple_InRangeImpl_i32_ref_25f61(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_77d59(this: *mut Self) {
        __Cr_tuple_39ed7::<InRangeImpl<i32>>::__Cr_dtor_45137(&raw mut (*this).inner_);
        DomainBase_dcb6::domain_implementor_dtor_cacaf(this as *mut DomainBase_dcb6);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_InRangeImpl_i32(
        this: *mut Self,
        mapper: ArbitraryBinopStructure_Lambda,
        inner: *mut InRangeImpl<i32>,
    ) {
        *(this as *mut DomainBase_dcb6) = DomainBase_dcb6::domain_implementor_new_5d453();
        __Cr_tuple_39ed7::<InRangeImpl<i32>>::ctor_InRangeImpl_i32_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_3f4fc(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<i32> {
        let mut seed =
            DomainBase_dcb6::domain_implementor_MaybeGetRandomSeed_BitGenRef_8350d(this as *mut DomainBase_dcb6, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_i32::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        __Cr_apply_Lambda_tuple_InRangeImpl_i32_ref_Lambda_ref_tuple_InRangeImpl_i32_ref_1370_90d58(
            &mut MapImpl_Lambda_InRangeImpl_i32_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_i32_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<i32>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_i32_ref(this: *const Self, v: *const __Cr_tuple_39ed7<i32>) -> bool {
        internal_ApplyIndex_1_Lambda_Lambda_54_a42b2(MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_dbd96(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_i32 {
        ParseWithDomainTuple_InRangeImpl_i32(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_i32_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<i32>,
    ) {
        SerializeWithDomainTuple_InRangeImpl_i32(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_i32_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<i32>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_3195a(MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246 {
    pub base: DomainBase_b566,
    pub mapper_: ExtMulPairwiseTree_Lambda,
    pub inner_: tuple_1b51,
    pub map_function_name_: basic_string_view<i8, char_traits_i8>,
}

impl rt::Destroy for MapImpl_Lambda_e246 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_e246) { MapImpl_Lambda_e246::dtor(this) }
}

impl MapImpl_Lambda_e246 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e246_ref_688f3(this: *mut Self, p1: *const Self) {
        DomainBase_b566::domain_implementor_ctor_T_14bf7(this as *mut DomainBase_b566, p1 as *const DomainBase_b566);
        tuple_1b51::__Cr_ctor_tuple_1b51_ref_4323e(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e246_ref_afbb1(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b566) = DomainBase_b566::domain_implementor_new_T_b2be5(p1 as *mut DomainBase_b566);
        tuple_1b51::__Cr_ctor_tuple_1b51_ref_5d9c9(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_1b51::dtor(&raw mut (*this).inner_);
        DomainBase_b566::domain_implementor_dtor_4d371(this as *mut DomainBase_b566);
    }

    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        mapper: ExtMulPairwiseTree_Lambda,
        inner: *mut ElementOfImpl_WasmOpcode,
        inner_3: *mut ElementOfImpl_WasmOpcode,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut InRangeImpl<u8>,
        inner_6: *mut ElementOfImpl_WasmOpcode,
        inner_7: *mut ElementOfImpl_WasmOpcode,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut InRangeImpl<u8>,
        inner_10: *mut ElementOfImpl_WasmOpcode,
        inner_11: *mut InRangeImpl<u8>,
        inner_12: *mut ArbitraryImpl_bool,
        inner_13: *mut ElementOfImpl_WasmOpcode,
        inner_14: *mut ArbitraryImpl_bool,
    ) {
        *(this as *mut DomainBase_b566) = DomainBase_b566::domain_implementor_new_fc1a7();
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
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> tuple_cefd {
        let mut seed =
            DomainBase_b566::domain_implementor_MaybeGetRandomSeed_BitGenRef_40ee5(this as *mut DomainBase_b566, prng);
        if __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_to_bool_const_47481(&raw const seed) {
            return *__Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_op_deref_0e987(&raw mut seed);
        }
        apply_Lambda_046c(&mut MapImpl_Lambda_e246_Init_Lambda { prng: &raw mut prng }, &raw mut (*this).inner_)
    }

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

    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_cefd) -> FuzzExtMulPairwiseTree {
        internal_ApplyIndex_13_Lambda_Lambda_54_c56f0(MapImpl_Lambda_e246_GetValue_Lambda { this_: this, v })
    }

    #[inline]
    pub unsafe fn FromValue(
        this: *const Self,
        p1: *const FuzzExtMulPairwiseTree,
    ) -> __Cr_optional_695cf<tuple_cefd, __optional_move_base_2b07> {
        __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_new_nullopt_t_5c5bd(nullopt)
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> MappedPrinter_Lambda_6af3 {
        MappedPrinter_Lambda_6af3 {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<tuple_cefd, __optional_move_base_2b07> {
        ParseWithDomainTuple_9a57(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_cefd) {
        SerializeWithDomainTuple_2e2e(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_cefd) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_13_Lambda_Lambda_54_198a7(MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_e38c = internal_MapImpl_1f82f<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
    ValType,
    __Cr_tuple_39ed7<usize>,
>;

impl rt::Destroy for MapImpl_Lambda_e38c {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_e38c) { MapImpl_Lambda_e38c::internal_dtor_6f3fe(this) }
}

impl MapImpl_Lambda_e38c {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e38c_ref_13540(this: *mut Self, p1: *const Self) {
        DomainBase_477f::ctor_DomainBase_477f_ref(this as *mut DomainBase_477f, p1 as *const DomainBase_477f);
        __Cr_tuple_39ed7::<AggregateOfImpl_NumType_1_7ad2>::__Cr_ctor_tuple_774c_ref_eeadb(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_e38c_ref_e4223(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_477f) = DomainBase_477f::domain_implementor_new_T_15daf(p1 as *mut DomainBase_477f);
        __Cr_tuple_39ed7::<AggregateOfImpl_NumType_1_7ad2>::__Cr_ctor_tuple_774c_ref_0c25b(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_6f3fe(this: *mut Self) {
        __Cr_tuple_39ed7::<AggregateOfImpl_NumType_1_7ad2>::__Cr_dtor_c3643(&raw mut (*this).inner_);
        DomainBase_477f::domain_implementor_dtor_cec89(this as *mut DomainBase_477f);
    }

    #[inline]
    pub unsafe fn ctor_string_view_Lambda_AggregateOfImpl_NumType_1_7a(
        this: *mut Self,
        map_function_name: basic_string_view<i8, char_traits_i8>,
        mapper: internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
        inner: *mut AggregateOfImpl_NumType_1_7ad2,
    ) {
        *(this as *mut DomainBase_477f) = DomainBase_477f::domain_implementor_new_46e54();
        __Cr_tuple_39ed7::<AggregateOfImpl_NumType_1_7ad2>::ctor_fd25(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = map_function_name;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_fb5a4(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
        let mut seed =
            DomainBase_477f::domain_implementor_MaybeGetRandomSeed_BitGenRef_60d6a(this as *mut DomainBase_477f, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_581d::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_375b(
            &mut MapImpl_Lambda_e38c_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_tuple_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_tuple_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) -> ValType {
        internal_ApplyIndex_1_Lambda_Lambda_54_01247(MapImpl_Lambda_e38c_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_b1fd6(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_581d {
        ParseWithDomainTuple_2b79(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_tuple_ElementOfImplCorpusType_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) {
        SerializeWithDomainTuple_7e3b(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_tuple_ElementOfImplCorpusType_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_8cac0(MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_96d37<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    V = ElementOfImplCorpusType,
    W = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    X = __tuple_impl_ce81,
    Y = __tuple_impl_5c39,
> {
    pub base:
        DomainBase<internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>, T, __Cr_tuple_5e5fd<U, V, W, X>>,
    pub mapper_: internal_no_adl_ConstructorOf_Lambda_1075_bcd37<T, Inner0, Inner1, Inner2>,
    pub inner_: __Cr_tuple_5e5fd<Inner0, Inner1, Inner2, Y>,
    pub map_function_name_: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W, X)>,
}

pub type MapImpl_Lambda_8872 = internal_MapImpl_96d37<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    FuzzBinopOp,
    i32,
    i32,
    __Cr_tuple_39ed7<i32>,
    __tuple_impl_8225,
    __tuple_impl_ce5d,
>;

impl rt::Destroy for MapImpl_Lambda_8872 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_8872) { MapImpl_Lambda_8872::internal_dtor_f68e5(this) }
}

impl MapImpl_Lambda_8872 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_8872_ref_f2905(this: *mut Self, p1: *const Self) {
        DomainBase_8d27::ctor_DomainBase_8d27_ref(this as *mut DomainBase_8d27, p1 as *const DomainBase_8d27);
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
    pub unsafe fn internal_dtor_f68e5(this: *mut Self) {
        tuple_InRangeImpl_i32_64c0::__Cr_dtor_6f10b(&raw mut (*this).inner_);
        DomainBase_8d27::domain_implementor_dtor_f57d2(this as *mut DomainBase_8d27);
    }

    #[inline]
    pub unsafe fn ctor_string_view_Lambda_InRangeImpl_i32_InRangeImpl_(
        this: *mut Self,
        map_function_name: basic_string_view<i8, char_traits_i8>,
        mapper: ConstructorOf_FuzzBinopOp_6c6f_Lambda,
        inner: *mut InRangeImpl<i32>,
        inner_4: *mut InRangeImpl<i32>,
        inner_5: *mut MapImpl_Lambda_InRangeImpl_i32,
    ) {
        *(this as *mut DomainBase_8d27) = DomainBase_8d27::domain_implementor_new_9146c();
        tuple_InRangeImpl_i32_64c0::ctor_InRangeImpl_i32_246d(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_e9c67(this: *mut Self, mut prng: BitGenRef) -> tuple_i32_i32_tuple_i32 {
        let mut seed =
            DomainBase_8d27::domain_implementor_MaybeGetRandomSeed_BitGenRef_3bba4(this as *mut DomainBase_8d27, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *__Cr_optional_695cf::<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1>::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_54e5(
            &mut MapImpl_Lambda_8872_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_i32_i32_tuple_i32_ref(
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_i32_i32_tuple_i32_ref(
        this: *const Self,
        v: *const tuple_i32_i32_tuple_i32,
    ) -> FuzzBinopOp {
        internal_ApplyIndex_3_Lambda_Lambda_54_e294d(MapImpl_Lambda_8872_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_87d8b(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1> {
        ParseWithDomainTuple_InRangeImpl_i32_8f61(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_i32_i32_tuple_i32_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple_i32_i32_tuple_i32,
    ) {
        SerializeWithDomainTuple_InRangeImpl_i32_70ab(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_i32_i32_tuple_i32_ref(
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
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_3383 = internal_MapImpl_96d37<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_f1ee,
    __tuple_impl_69ad,
>;

impl rt::Destroy for MapImpl_Lambda_3383 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_3383) { MapImpl_Lambda_3383::internal_dtor_29948(this) }
}

impl MapImpl_Lambda_3383 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_3383_ref_50ce6(this: *mut Self, p1: *const Self) {
        DomainBase_6998::ctor_DomainBase_6998_ref(this as *mut DomainBase_6998, p1 as *const DomainBase_6998);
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
    pub unsafe fn internal_dtor_29948(this: *mut Self) {
        tuple_f5b0::__Cr_dtor_f0bef(&raw mut (*this).inner_);
        DomainBase_6998::domain_implementor_dtor_17ffb(this as *mut DomainBase_6998);
    }

    #[inline]
    pub unsafe fn ctor_string_view_Lambda_VariantOfImpl_53a7_ElementOf(
        this: *mut Self,
        map_function_name: basic_string_view<i8, char_traits_i8>,
        mapper: ConstructorOf_RefType_d3ff_Lambda,
        inner: *mut VariantOfImpl_53a7,
        inner_4: *mut ElementOfImpl_SharedFlag,
        inner_5: *mut ElementOfImpl<Nullability>,
    ) {
        *(this as *mut DomainBase_6998) = DomainBase_6998::domain_implementor_new_303d5();
        tuple_f5b0::ctor_6d45(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_efa09(this: *mut Self, mut prng: BitGenRef) -> tuple_7caf {
        let mut seed =
            DomainBase_6998::domain_implementor_MaybeGetRandomSeed_BitGenRef_ce431(this as *mut DomainBase_6998, prng);
        if __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_to_bool_const_f2ef7(&raw const seed) {
            return *__Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_op_deref_6b635(&raw mut seed);
        }
        apply_Lambda_dc5b(
            &mut MapImpl_Lambda_3383_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const tuple_7caf) -> RefType {
        internal_ApplyIndex_3_Lambda_Lambda_54_28bf5(MapImpl_Lambda_3383_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_4b749(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<tuple_7caf, __optional_move_base_1756> {
        ParseWithDomainTuple_78c5(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const tuple_7caf) {
        SerializeWithDomainTuple_7e8f(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const tuple_7caf) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_3_Lambda_Lambda_54_3a0ca(MapImpl_Lambda_3383_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_4042 =
    internal_MapImpl_96d37<VariantOfImpl_fd79, ArbitraryImpl_bool, OneOfImpl_bebd, SubType, variant_00fe, bool>;

impl rt::Destroy for MapImpl_Lambda_4042 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_4042) { MapImpl_Lambda_4042::internal_dtor_6989c(this) }
}

impl MapImpl_Lambda_4042 {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_4042_ref_ca384(this: *mut Self, p1: *const Self) {
        DomainBase_0266::ctor_DomainBase_0266_ref(this as *mut DomainBase_0266, p1 as *const DomainBase_0266);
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
    pub unsafe fn internal_dtor_6989c(this: *mut Self) {
        tuple_0e87::__Cr_dtor_6e775(&raw mut (*this).inner_);
        DomainBase_0266::domain_implementor_dtor_4229f(this as *mut DomainBase_0266);
    }

    #[inline]
    pub unsafe fn ctor_string_view_Lambda_VariantOfImpl_fd79_Arbitrary(
        this: *mut Self,
        map_function_name: basic_string_view<i8, char_traits_i8>,
        mapper: ConstructorOf_SubType_ccc0_Lambda,
        inner: *mut VariantOfImpl_fd79,
        inner_4: *mut ArbitraryImpl_bool,
        inner_5: *mut OneOfImpl_bebd,
    ) {
        *(this as *mut DomainBase_0266) = DomainBase_0266::domain_implementor_new_91ff4();
        tuple_0e87::ctor_b6ad(&raw mut (*this).inner_, inner, inner_4, inner_5);
        (*this).map_function_name_ = map_function_name;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_72162(ret: *mut tuple_d73d, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::local!(seed, __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>);
            DomainBase_0266::domain_implementor_MaybeGetRandomSeed_BitGenRef_e19fc(
                seed,
                this as *mut DomainBase_0266,
                prng,
            );
            let _seed = rt::guard(seed);
            if __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_to_bool_const_a816d(seed) {
                tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(
                    ret,
                    __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_op_deref_3969b(seed),
                );
                return;
            }
        }
        apply_Lambda_518c(
            ret,
            &mut MapImpl_Lambda_4042_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        );
    }

    #[inline]
    pub unsafe fn Mutate_tuple_d73d_ref(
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_d73d_ref(ret: *mut SubType, this: *const Self, v: *const tuple_d73d) {
        internal_ApplyIndex_3_Lambda_Lambda_54_7b7d7(
            ret,
            MapImpl_Lambda_4042_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn FromValue_SubType_ref(
        ret: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>,
        this: *const Self,
        p1: *const SubType,
    ) {
        *ret = __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_new_nullopt_t_77985(nullopt);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_07ce7(
        ret: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainTuple_73e0(ret, &raw const (*this).inner_, obj, 0);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_d73d_ref(ret: *mut IRObject, this: *const Self, v: *const tuple_d73d) {
        SerializeWithDomainTuple_5d71(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_d73d_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_d73d,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_3_Lambda_Lambda_54_0c06b(MapImpl_Lambda_4042_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_Lambda_5faa = internal_MapImpl_1f82f<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
    ValType,
    variant_09ab,
>;

impl rt::Destroy for MapImpl_Lambda_5faa {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_Lambda_5faa) { MapImpl_Lambda_5faa::internal_dtor_69131(this) }
}

impl MapImpl_Lambda_5faa {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_5faa_ref_aae81(this: *mut Self, p1: *const Self) {
        DomainBase_1a5a::domain_implementor_ctor_T_d5239(this as *mut DomainBase_1a5a, p1 as *const DomainBase_1a5a);
        __Cr_tuple_39ed7::<VariantOfImpl_8c94>::__Cr_ctor_tuple_9af5_ref_fb33f(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_Lambda_5faa_ref_79ced(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_1a5a) = DomainBase_1a5a::domain_implementor_new_T_15daf(p1 as *mut DomainBase_1a5a);
        __Cr_tuple_39ed7::<VariantOfImpl_8c94>::__Cr_ctor_tuple_9af5_ref_e6ac2(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_69131(this: *mut Self) {
        __Cr_tuple_39ed7::<VariantOfImpl_8c94>::__Cr_dtor_825ba(&raw mut (*this).inner_);
        DomainBase_1a5a::domain_implementor_dtor_cec89(this as *mut DomainBase_1a5a);
    }

    #[inline]
    pub unsafe fn ctor_string_view_Lambda_VariantOfImpl_8c94(
        this: *mut Self,
        map_function_name: basic_string_view<i8, char_traits_i8>,
        mapper: internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
        inner: *mut VariantOfImpl_8c94,
    ) {
        *(this as *mut DomainBase_1a5a) = DomainBase_1a5a::domain_implementor_new_b3e13();
        __Cr_tuple_39ed7::<VariantOfImpl_8c94>::ctor_6c0f(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = map_function_name;
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_bcf7d(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> __Cr_tuple_39ed7<variant_09ab> {
        let mut seed =
            DomainBase_1a5a::domain_implementor_MaybeGetRandomSeed_BitGenRef_17802(this as *mut DomainBase_1a5a, prng);
        if optional_a48c::__Cr_to_bool_const_f2ef7(&raw const seed) {
            return *optional_a48c::__Cr_op_deref_6b635(&raw mut seed);
        }
        apply_Lambda_b2a3(
            &mut MapImpl_Lambda_5faa_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_8365_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<variant_09ab>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_8365_ref(this: *const Self, v: *const __Cr_tuple_39ed7<variant_09ab>) -> ValType {
        internal_ApplyIndex_1_Lambda_Lambda_54_588df(MapImpl_Lambda_5faa_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_4a038(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_a48c {
        ParseWithDomainTuple_ed81(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_8365_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_09ab>,
    ) {
        SerializeWithDomainTuple_e702(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_8365_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<variant_09ab>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_aae58(MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_fn_9d1d = internal_MapImpl_1f82f<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    Value,
    list_tuple_string_CopyableAny,
>;

impl rt::Destroy for MapImpl_fn_9d1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_9d1d) { MapImpl_fn_9d1d::internal_dtor_1c3d6(this) }
}

impl MapImpl_fn_9d1d {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_9d1d_ref_7c02c(this: *mut Self, p1: *const Self) {
        DomainBase_9dba::ctor_DomainBase_9dba_ref(this as *mut DomainBase_9dba, p1 as *const DomainBase_9dba);
        (*this).mapper_ = (*p1).mapper_;
        tuple_6925::__Cr_ctor_tuple_6925_ref_ae4e2(&raw mut (*this).inner_, &raw const (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_9d1d_ref_9c187(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9dba) = DomainBase_9dba::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_9dba);
        (*this).mapper_ = (*p1).mapper_;
        tuple_6925::__Cr_ctor_tuple_6925_ref_15eb2(&raw mut (*this).inner_, &raw mut (*p1).inner_);
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_1c3d6(this: *mut Self) {
        tuple_6925::__Cr_dtor_2929c(&raw mut (*this).inner_);
        DomainBase_9dba::domain_implementor_dtor_b87ef(this as *mut DomainBase_9dba);
    }

    #[inline]
    pub unsafe fn ctor_fn_AssociativeContainerOfImpl_map_string_Value_(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut Value, *const map_string_Value)>,
        inner: *mut AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    ) {
        *(this as *mut DomainBase_9dba) = DomainBase_9dba::domain_implementor_new_95497();
        (*this).mapper_ = mapper;
        tuple_6925::ctor_7a74(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_64fde(
        ret: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(optional_720b);
            DomainBase_9dba::domain_implementor_MaybeGetRandomSeed_BitGenRef_c879d(
                &raw mut seed,
                this as *mut DomainBase_9dba,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_720b::__Cr_to_bool_const_a5a8d(&raw const seed) {
                __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_tuple_list_tuple_string_CopyableAny_ref(
                    ret,
                    optional_720b::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_908b(
            ret,
            &mut MapImpl_fn_9d1d_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        );
    }

    #[inline]
    pub unsafe fn Mutate_tuple_list_tuple_string_CopyableAny_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_list_tuple_string_CopyableAny_ref(
        ret: *mut Value,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_c700f(
            ret,
            MapImpl_fn_9d1d_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_faa8e(
        ret: *mut optional_720b,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainTuple_41d1(ret, &raw const (*this).inner_, obj, 0);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_list_tuple_string_CopyableAny_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        SerializeWithDomainTuple_02fc(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_list_tuple_string_CopyableAny_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_66281(MapImpl_fn_9d1d_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_fn_fb3d = internal_MapImpl_1f82f<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
    Value,
    list_CopyableAny,
>;

impl rt::Destroy for MapImpl_fn_fb3d {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_fb3d) { MapImpl_fn_fb3d::internal_dtor_471eb(this) }
}

impl MapImpl_fn_fb3d {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_fb3d_ref_d80e3(this: *mut Self, p1: *const Self) {
        DomainBase_dafb::ctor_DomainBase_dafb_ref(this as *mut DomainBase_dafb, p1 as *const DomainBase_dafb);
        (*this).mapper_ = (*p1).mapper_;
        __Cr_tuple_39ed7::<SequenceContainerOfImpl_vector_Value_Domain_Value>::__Cr_ctor_tuple_aa9f_ref_b0350(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_fb3d_ref_cf7c1(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_dafb) = DomainBase_dafb::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_dafb);
        (*this).mapper_ = (*p1).mapper_;
        __Cr_tuple_39ed7::<SequenceContainerOfImpl_vector_Value_Domain_Value>::__Cr_ctor_tuple_aa9f_ref_949dc(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_471eb(this: *mut Self) {
        __Cr_tuple_39ed7::<SequenceContainerOfImpl_vector_Value_Domain_Value>::__Cr_dtor_2c628(&raw mut (*this).inner_);
        DomainBase_dafb::domain_implementor_dtor_68d19(this as *mut DomainBase_dafb);
    }

    #[inline]
    pub unsafe fn ctor_fn_SequenceContainerOfImpl_vector_Value_Domain_(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        inner: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
    ) {
        *(this as *mut DomainBase_dafb) = DomainBase_dafb::domain_implementor_new_30a43();
        (*this).mapper_ = mapper;
        __Cr_tuple_39ed7::<SequenceContainerOfImpl_vector_Value_Domain_Value>::ctor_a7cd(
            &raw mut (*this).inner_,
            inner,
        );
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_3931d(
        ret: *mut __Cr_tuple_39ed7<list_CopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(optional_tuple_list_CopyableAny);
            DomainBase_dafb::domain_implementor_MaybeGetRandomSeed_BitGenRef_5bdb9(
                &raw mut seed,
                this as *mut DomainBase_dafb,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_list_CopyableAny::__Cr_to_bool_const_a5a8d(&raw const seed) {
                __Cr_tuple_39ed7::<list_CopyableAny>::ctor_tuple_list_CopyableAny_ref(
                    ret,
                    optional_tuple_list_CopyableAny::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_e49a(
            ret,
            &mut MapImpl_fn_fb3d_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        );
    }

    #[inline]
    pub unsafe fn Mutate_tuple_list_CopyableAny_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<list_CopyableAny>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_list_CopyableAny_ref(
        ret: *mut Value,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_e35a8(
            ret,
            MapImpl_fn_fb3d_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_bca28(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainTuple_fdf6(ret, &raw const (*this).inner_, obj, 0);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_list_CopyableAny_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        SerializeWithDomainTuple_8427(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_list_CopyableAny_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_2b3eb(MapImpl_fn_fb3d_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

pub type MapImpl_fn_Domain_Value = internal_MapImpl_1f82f<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

impl rt::Destroy for MapImpl_fn_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImpl_fn_Domain_Value) { MapImpl_fn_Domain_Value::internal_dtor_ed073(this) }
}

impl MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_Domain_Value_ref_f8ae6(this: *mut Self, p1: *const Self) {
        DomainBase_b413::ctor_DomainBase_b413_ref(this as *mut DomainBase_b413, p1 as *const DomainBase_b413);
        (*this).mapper_ = (*p1).mapper_;
        __Cr_tuple_39ed7::<Domain<Value>>::__Cr_ctor_tuple_Domain_Value_ref_40b83(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_ctor_MapImpl_fn_Domain_Value_ref_9bf10(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b413) = DomainBase_b413::domain_implementor_new_T_04887(p1 as *mut DomainBase_b413);
        (*this).mapper_ = (*p1).mapper_;
        __Cr_tuple_39ed7::<Domain<Value>>::__Cr_ctor_tuple_Domain_Value_ref_ec561(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
        (*this).map_function_name_ = (*p1).map_function_name_;
    }

    #[inline]
    pub unsafe fn internal_dtor_ed073(this: *mut Self) {
        __Cr_tuple_39ed7::<Domain<Value>>::__Cr_dtor_ca5fd(&raw mut (*this).inner_);
        DomainBase_b413::domain_implementor_dtor_db259(this as *mut DomainBase_b413);
    }

    #[inline]
    pub unsafe fn ctor_fn_Domain_Value(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
        inner: *mut Domain<Value>,
    ) {
        *(this as *mut DomainBase_b413) = DomainBase_b413::domain_implementor_new_84ae1();
        (*this).mapper_ = mapper;
        __Cr_tuple_39ed7::<Domain<Value>>::ctor_Domain_Value_0(&raw mut (*this).inner_, inner);
        (*this).map_function_name_ = basic_string_view::<i8, char_traits_i8>::new();
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_d3b75(
        ret: *mut __Cr_tuple_39ed7<CopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(optional_tuple_CopyableAny);
            DomainBase_b413::domain_implementor_MaybeGetRandomSeed_BitGenRef_b7e58(
                &raw mut seed,
                this as *mut DomainBase_b413,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_tuple_CopyableAny::__Cr_to_bool_const_a5a8d(&raw const seed) {
                *ret = __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_f755c(
                    optional_tuple_CopyableAny::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        apply_Lambda_tuple_Domain_Value_ref(
            ret,
            &mut MapImpl_fn_Domain_Value_Init_Lambda { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner_,
        );
    }

    #[inline]
    pub unsafe fn Mutate_tuple_CopyableAny_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<CopyableAny>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_CopyableAny_ref(
        ret: *mut basic_string<i8>,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<CopyableAny>,
    ) {
        internal_ApplyIndex_1_Lambda_Lambda_54_a45cd(
            ret,
            MapImpl_fn_Domain_Value_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_18360(
        ret: *mut optional_tuple_CopyableAny,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainTuple_Domain_Value(ret, &raw const (*this).inner_, obj, 0);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_CopyableAny_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<CopyableAny>,
    ) {
        SerializeWithDomainTuple_Domain_Value(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_CopyableAny_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<CopyableAny>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_c7bec(MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Init_Lambda_57_9959f<Mapper, Inner0> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, Inner0)>,
}

pub type MapImpl_Lambda_06ff_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<u8>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>;

pub type MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryJsonPrimitive_Lambda<basic_string<i8>>, ArbitraryImpl_string>;

pub type MapImpl_Lambda_5faa_Init_Lambda = internal_MapImpl_Init_Lambda_57_9959f<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
>;

pub type MapImpl_fn_9d1d_Init_Lambda = internal_MapImpl_Init_Lambda_57_9959f<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Init_Lambda_57_7377b<Mapper, Inner0, Inner1, Inner2> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, Inner0, Inner1, Inner2)>,
}

pub type MapImpl_Lambda_8872_Init_Lambda = internal_MapImpl_Init_Lambda_57_7377b<
    ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
>;

pub type MapImpl_Lambda_3383_Init_Lambda = internal_MapImpl_Init_Lambda_57_7377b<
    ConstructorOf_RefType_d3ff_Lambda,
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
>;

pub type MapImpl_Lambda_3ac6_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<u16>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>;

pub type MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryJsonPrimitive_Lambda<f64>, ArbitraryImpl_f64>;

pub type MapImpl_Lambda_4042_Init_Lambda = internal_MapImpl_Init_Lambda_57_7377b<
    ConstructorOf_SubType_ccc0_Lambda,
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_7e9ad =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<u8>, InRangeImpl<i8>>;

pub type MapImpl_Lambda_e38c_Init_Lambda = internal_MapImpl_Init_Lambda_57_9959f<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_Init_Lambda_57_27c4a =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>>;

pub type MapImpl_fn_fb3d_Init_Lambda = internal_MapImpl_Init_Lambda_57_9959f<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
>;

pub type MapImpl_fn_Domain_Value_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<Option<unsafe fn(*mut basic_string<i8>, *const Value)>, Domain<Value>>;

pub type MapImpl_Lambda_InRangeImpl_i32_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBinopStructure_Lambda, InRangeImpl<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_Init_Lambda {
    pub prng: *mut BitGenRef,
}

pub type MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda =
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryJsonPrimitive_Lambda<bool>, ArbitraryImpl_bool>;

impl MapImpl_Lambda_ArbitraryImpl_bool_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_bool(this: *const Self, inner: *mut ArbitraryImpl_bool) -> __Cr_tuple_39ed7<bool> {
        __Cr_tuple_39ed7::<bool>::__Cr_new_T_617_7c417(ArbitraryImpl_bool::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_f64(this: *const Self, inner: *mut ArbitraryImpl_f64) -> __Cr_tuple_39ed7<f64> {
        __Cr_tuple_39ed7::<f64>::__Cr_new_T_617_7c417(ArbitraryImpl_f64::Init(inner, *(*this).prng))
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_string(
        ret: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        this: *const Self,
        inner: *mut ArbitraryImpl_string,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SequenceContainerOfImplBase_727b::internal_Init_BitGenRef_1d092(
                t_1.p(),
                inner as *mut SequenceContainerOfImplBase_727b,
                *(*this).prng,
            );
            __Cr_tuple_39ed7::<basic_string<i8>>::ctor_string_0(ret, t_1.live());
        }
    }
}

impl internal_MapImpl_Init_Lambda_57_9959f<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7> {
    #[inline]
    pub unsafe fn call_31a9(
        this: *const Self,
        inner: *mut OneOfImpl_9ab7,
    ) -> __Cr_tuple_39ed7<variant_ExitCodeT_SignalT> {
        __Cr_tuple_39ed7::<variant_ExitCodeT_SignalT>::__Cr_new_T_617_7c417(
            OneOfImpl_9ab7::internal_Init_BitGenRef_93a1a(inner, *(*this).prng),
        )
    }
}

impl<T: Copy> internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn call(this: *const Self, inner: *mut InRangeImpl<i8>) -> __Cr_tuple_39ed7<i8> {
        __Cr_tuple_39ed7::<i8>::__Cr_new_T_617_7c417(InRangeImpl::<i8>::internal_Init_BitGenRef_7a4ff(
            inner,
            *(*this).prng,
        ))
    }
}

impl<T: Copy>
    internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<T>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>
{
    #[inline]
    pub unsafe fn call_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref(
        this: *const Self,
        inner: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    ) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
        __Cr_tuple_39ed7::<variant_i8_ElementOfImplCorpusType>::__Cr_new_T_617_7c417(
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::internal_Init_BitGenRef_9952d(inner, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_Init_Lambda {
    #[inline]
    pub unsafe fn call_InRangeImpl_i32(this: *const Self, inner: *mut InRangeImpl<i32>) -> __Cr_tuple_39ed7<i32> {
        __Cr_tuple_39ed7::<i32>::__Cr_new_T_617_7c417(InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(
            inner,
            *(*this).prng,
        ))
    }
}

impl MapImpl_Lambda_e246_Init_Lambda {
    #[inline]
    pub unsafe fn call_16fd(
        this: *const Self,
        inner: *mut ElementOfImpl_WasmOpcode,
        inner_2: *mut ElementOfImpl_WasmOpcode,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut ElementOfImpl_WasmOpcode,
        inner_6: *mut ElementOfImpl_WasmOpcode,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut ElementOfImpl_WasmOpcode,
        inner_10: *mut InRangeImpl<u8>,
        inner_11: *mut ArbitraryImpl_bool,
        inner_12: *mut ElementOfImpl_WasmOpcode,
        inner_13: *mut ArbitraryImpl_bool,
    ) -> tuple_cefd {
        tuple_cefd::new_3a82(
            ElementOfImpl_WasmOpcode::Init(inner, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_2, *(*this).prng),
            InRangeImpl::<u8>::internal_Init_BitGenRef_8b47b(inner_3, *(*this).prng),
            InRangeImpl::<u8>::internal_Init_BitGenRef_8b47b(inner_4, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_5, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_6, *(*this).prng),
            InRangeImpl::<u8>::internal_Init_BitGenRef_8b47b(inner_7, *(*this).prng),
            InRangeImpl::<u8>::internal_Init_BitGenRef_8b47b(inner_8, *(*this).prng),
            ElementOfImpl_WasmOpcode::Init(inner_9, *(*this).prng),
            InRangeImpl::<u8>::internal_Init_BitGenRef_8b47b(inner_10, *(*this).prng),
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
    ) -> __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>> {
        __Cr_tuple_39ed7::<__Cr_tuple_39ed7<usize>>::__Cr_new_T_617_7c417(
            AggregateOfImpl_NumType_1_7ad2::internal_Init_BitGenRef_864e1(inner, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_8872_Init_Lambda {
    #[inline]
    pub unsafe fn call_InRangeImpl_i32_68ce(
        this: *const Self,
        inner: *mut InRangeImpl<i32>,
        inner_2: *mut InRangeImpl<i32>,
        inner_3: *mut MapImpl_Lambda_InRangeImpl_i32,
    ) -> tuple_i32_i32_tuple_i32 {
        tuple_i32_i32_tuple_i32::new_i32_i32_tuple_i32_0(
            InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(inner, *(*this).prng),
            InRangeImpl::<i32>::internal_Init_BitGenRef_77b4f(inner_2, *(*this).prng),
            MapImpl_Lambda_InRangeImpl_i32::internal_Init_BitGenRef_3f4fc(inner_3, *(*this).prng),
        )
    }
}

impl MapImpl_Lambda_3383_Init_Lambda {
    #[inline]
    pub unsafe fn call_4a4f(
        this: *const Self,
        inner: *mut VariantOfImpl_53a7,
        inner_2: *mut ElementOfImpl_SharedFlag,
        inner_3: *mut ElementOfImpl<Nullability>,
    ) -> tuple_7caf {
        tuple_7caf::new_1c3c(
            VariantOfImpl_53a7::internal_Init_BitGenRef_1868c(inner, *(*this).prng),
            ElementOfImpl_SharedFlag::internal_Init_BitGenRef_206b1(inner_2, *(*this).prng),
            <ElementOfImpl<Nullability>>::internal_Init_BitGenRef_25e38(inner_3, *(*this).prng),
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
            rt::temp!(t_1, variant_00fe);
            VariantOfImpl_fd79::Init(t_1.p(), inner, *(*this).prng);
            tuple_d73d::ctor_1d01(
                ret,
                t_1.live(),
                &mut ArbitraryImpl_bool::Init(inner_2, *(*this).prng),
                &mut OneOfImpl_bebd::internal_Init_BitGenRef_43c0f(inner_3, *(*this).prng),
            );
        }
    }
}

impl MapImpl_Lambda_5faa_Init_Lambda {
    #[inline]
    pub unsafe fn call_992b(this: *const Self, inner: *mut VariantOfImpl_8c94) -> __Cr_tuple_39ed7<variant_09ab> {
        __Cr_tuple_39ed7::<variant_09ab>::__Cr_new_T_617_09985(&mut VariantOfImpl_8c94::internal_Init_BitGenRef_94a51(
            inner,
            *(*this).prng,
        ))
    }
}

impl MapImpl_fn_9d1d_Init_Lambda {
    #[inline]
    pub unsafe fn call_084d(
        ret: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    ) {
        {
            rt::temp!(t_1, list_tuple_string_CopyableAny);
            <AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>::internal_Init_BitGenRef_4dc15(
                t_1.p(),
                inner,
                *(*this).prng,
            );
            __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::ctor_617(ret, t_1.live());
        }
    }
}

impl MapImpl_fn_fb3d_Init_Lambda {
    #[inline]
    pub unsafe fn call_613a(
        ret: *mut __Cr_tuple_39ed7<list_CopyableAny>,
        this: *const Self,
        inner: *mut SequenceContainerOfImpl_vector_Value_Domain_Value,
    ) {
        {
            rt::temp!(t_1, list_CopyableAny);
            SequenceContainerOfImplBase_b9c3::internal_Init_BitGenRef_6dadc(
                t_1.p(),
                inner as *mut SequenceContainerOfImplBase_b9c3,
                *(*this).prng,
            );
            __Cr_tuple_39ed7::<list_CopyableAny>::ctor_617(ret, t_1.live());
        }
    }
}

impl MapImpl_fn_Domain_Value_Init_Lambda {
    #[inline]
    pub unsafe fn call_Domain_Value(
        ret: *mut __Cr_tuple_39ed7<CopyableAny>,
        this: *const Self,
        inner: *mut Domain<Value>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), inner, *(*this).prng);
            __Cr_tuple_39ed7::<CopyableAny>::new_CopyableAny_0(t_1.live())
        };
    }
}

impl<T: Copy>
    internal_MapImpl_1f82f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>, T, i8, __Cr_vector_a38e9<T, allocator<T>>>
{
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<i8>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_Lambda_54_dd693::<T>(internal_MapImpl_Mutate_Lambda_64_5817b::<
            ArbitraryBytes_Lambda<T>,
            InRangeImpl<i8>,
            T,
            i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_6bc5b(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_i8 {
        ParseWithDomainTuple_InRangeImpl_i8(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const __Cr_tuple_39ed7<i8>) {
        SerializeWithDomainTuple_InRangeImpl_i8(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const __Cr_tuple_39ed7<i8>) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_Lambda_54_4e9a7::<T>(internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265::<
            ArbitraryBytes_Lambda<T>,
            InRangeImpl<i8>,
            T,
            i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

impl<T: Copy>
    internal_MapImpl_1f82f<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        T,
        variant_i8_ElementOfImplCorpusType,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn Mutate_tuple_e895_ref(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        internal_ApplyIndex_Lambda_54_0a62d::<T>(internal_MapImpl_Mutate_Lambda_64_5817b::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_c8677(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_f4fa {
        ParseWithDomainTuple_55a2(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_e895_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) {
        SerializeWithDomainTuple_684a(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_e895_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_Lambda_54_4f0ad::<T>(internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Mutate_Lambda_64_e33cd<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    V = ElementOfImplCorpusType,
    W = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    X = __tuple_impl_ce81,
    Y = __tuple_impl_5c39,
> {
    pub this_: *mut internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub val: *mut __Cr_tuple_5e5fd<U, V, W, X>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type MapImpl_Lambda_8872_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_e33cd<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    FuzzBinopOp,
    i32,
    i32,
    __Cr_tuple_39ed7<i32>,
    __tuple_impl_8225,
    __tuple_impl_ce5d,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_Mutate_Lambda {
    pub this_: *mut MapImpl_Lambda_e246,
    pub val: *mut tuple_cefd,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

pub type MapImpl_Lambda_3383_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_e33cd<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_f1ee,
    __tuple_impl_69ad,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_Mutate_Lambda_64_5817b<Mapper, Inner0, T, U, V = __Cr_vector_a38e9<T, allocator<T>>> {
    pub this_: *mut internal_MapImpl_1f82f<Mapper, Inner0, T, U, V>,
    pub val: *mut __Cr_tuple_39ed7<U>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImpl_fn_Domain_Value_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImpl_fn_fb3d_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
    Value,
    list_CopyableAny,
>;

pub type MapImpl_Lambda_5faa_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
    ValType,
    variant_09ab,
>;

pub type MapImpl_Lambda_ArbitraryImpl_bool_Mutate_Lambda =
    internal_MapImpl_Mutate_Lambda_64_5817b<ArbitraryJsonPrimitive_Lambda<bool>, ArbitraryImpl_bool, Value, bool>;

pub type MapImpl_Lambda_e38c_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
    ValType,
    __Cr_tuple_39ed7<usize>,
>;

pub type MapImpl_Lambda_06ff_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    ArbitraryBytes_Lambda<u8>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u8,
    variant_i8_ElementOfImplCorpusType,
    vector_JsType,
>;

pub type MapImpl_Lambda_ArbitraryImpl_f64_Mutate_Lambda =
    internal_MapImpl_Mutate_Lambda_64_5817b<ArbitraryJsonPrimitive_Lambda<f64>, ArbitraryImpl_f64, Value, f64>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_f14ad =
    internal_MapImpl_Mutate_Lambda_64_5817b<ArbitraryBytes_Lambda<u8>, InRangeImpl<i8>, u8, i8, vector_JsType>;

pub type MapImpl_fn_9d1d_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    Value,
    list_tuple_string_CopyableAny,
>;

pub type MapImpl_Lambda_4042_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_e33cd<
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    SubType,
    variant_00fe,
    bool,
>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_Mutate_Lambda_64_35321 =
    internal_MapImpl_Mutate_Lambda_64_5817b<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImpl_Lambda_ArbitraryImpl_string_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
    ArbitraryImpl_string,
    Value,
    basic_string<i8>,
>;

pub type MapImpl_Lambda_1679_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    ArbitraryFlags_Lambda_54,
    OneOfImpl_9ab7,
    Flags<i32>,
    variant_ExitCodeT_SignalT,
>;

pub type MapImpl_Lambda_3ac6_Mutate_Lambda = internal_MapImpl_Mutate_Lambda_64_5817b<
    ArbitraryBytes_Lambda<u16>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u16,
    variant_i8_ElementOfImplCorpusType,
>;

pub type MapImpl_Lambda_InRangeImpl_i32_Mutate_Lambda =
    internal_MapImpl_Mutate_Lambda_64_5817b<ArbitraryBinopStructure_Lambda, InRangeImpl<i32>, bool, i32, vector_bool>;

impl MapImpl_Lambda_ArbitraryImpl_bool_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_33ffa(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryImpl_bool::Mutate(
            __Cr_get_T_1086_a7505::<ArbitraryImpl_bool>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_9217a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryImpl_f64::Mutate(
            __Cr_get_T_1086_a7505::<ArbitraryImpl_f64>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<f64>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_db78c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ContainerOfImplBase_80f1::internal_Mutate_string_ref_BitGenRef_MutationMetadata_ref_bool_2522b(
            __Cr_get_T_1086_a7505::<ArbitraryImpl_string>(&raw mut (*(*this).this_).inner_)
                as *mut ContainerOfImplBase_80f1,
            __Cr_get_T_1086_a7505::<basic_string<i8>>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_1679_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_b5de7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        OneOfImpl_9ab7::Mutate_variant_Flag_Flag_ref(
            __Cr_get_T_1086_a7505::<OneOfImpl_9ab7>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<variant_ExitCodeT_SignalT>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<T: Copy>
    internal_MapImpl_Mutate_Lambda_64_5817b<
        ArbitraryBytes_Lambda<T>,
        InRangeImpl<i8>,
        T,
        i8,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_64_eaa03(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        InRangeImpl::<i8>::Mutate(
            __Cr_get_T_1086_a7505::<InRangeImpl<i8>>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<i8>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<T: Copy>
    internal_MapImpl_Mutate_Lambda_64_5817b<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        T,
        variant_i8_ElementOfImplCorpusType,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_64_156d3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::Mutate_variant_i8_ElementOfImplCorpusType_ref(
            __Cr_get_T_1086_a7505::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<variant_i8_ElementOfImplCorpusType>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_78620(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        InRangeImpl::<i32>::Mutate_i32_ref(
            __Cr_get_T_1086_a7505::<InRangeImpl<i32>>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<i32>((*this).val),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
        I_6: integral_constant<usize>,
        I_7: integral_constant<usize>,
        I_8: integral_constant<usize>,
        I_9: integral_constant<usize>,
        I_10: integral_constant<usize>,
        I_11: integral_constant<usize>,
        I_12: integral_constant<usize>,
        I_13: integral_constant<usize>,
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
        InRangeImpl::<u8>::Mutate_u8_ref(
            get_2_6d11(&raw mut (*(*this).this_).inner_),
            get_2_7c2a((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::Mutate_u8_ref(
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
        InRangeImpl::<u8>::Mutate_u8_ref(
            get_6_07f0(&raw mut (*(*this).this_).inner_),
            get_6_d5c4((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::Mutate_u8_ref(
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
        InRangeImpl::<u8>::Mutate_u8_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_575a3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        AggregateOfImpl_NumType_1_7ad2::Mutate_tuple_ElementOfImplCorpusType_ref(
            __Cr_get_T_1086_a7505::<AggregateOfImpl_NumType_1_7ad2>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<__Cr_tuple_39ed7<usize>>((*this).val),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        InRangeImpl::<i32>::Mutate_i32_ref(
            get_0_fc86(&raw mut (*(*this).this_).inner_),
            get_0_i32_i32_tuple_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<i32>::Mutate_i32_ref(
            get_1_a8ed(&raw mut (*(*this).this_).inner_),
            get_1_i32_i32_tuple_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        MapImpl_Lambda_InRangeImpl_i32::Mutate_tuple_i32_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        VariantOfImpl_53a7::Mutate_variant_ElementOfImplCorpusType_u32_ref(
            get_0_e3d8(&raw mut (*(*this).this_).inner_),
            get_0_3473((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImpl_SharedFlag::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            get_1_698f(&raw mut (*(*this).this_).inner_),
            get_1_efae((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        <ElementOfImpl<Nullability>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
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
        OneOfImpl_bebd::Mutate_variant_ElementOfImplCorpusType_u32_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_1ad51(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        VariantOfImpl_8c94::Mutate(
            __Cr_get_T_1086_a7505::<VariantOfImpl_8c94>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<variant_09ab>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_9d1d_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_40ec6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ContainerOfImplBase_7ef9::Mutate_list_tuple_string_CopyableAny_ref(
            __Cr_get_T_1086_a7505::<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>(
                &raw mut (*(*this).this_).inner_,
            ) as *mut ContainerOfImplBase_7ef9,
            __Cr_get_T_1086_a7505::<list_tuple_string_CopyableAny>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_fb3d_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_83982(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ContainerOfImplBase_69ee::internal_Mutate_list_CopyableAny_ref_BitGenRef_MutationMetadata_b6246(
            __Cr_get_T_1086_a7505::<SequenceContainerOfImpl_vector_Value_Domain_Value>(&raw mut (*(*this).this_).inner_)
                as *mut ContainerOfImplBase_69ee,
            __Cr_get_T_1086_a7505::<list_CopyableAny>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImpl_fn_Domain_Value_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_64_1c130(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            __Cr_get_T_1086_a7505::<Domain<Value>>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<CopyableAny>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_GetValue_Lambda_72_aabef<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    V = ElementOfImplCorpusType,
    W = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    X = __tuple_impl_ce81,
    Y = __tuple_impl_5c39,
> {
    pub this_: *const internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub v: *const __Cr_tuple_5e5fd<U, V, W, X>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type MapImpl_Lambda_8872_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_aabef<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    FuzzBinopOp,
    i32,
    i32,
    __Cr_tuple_39ed7<i32>,
    __tuple_impl_8225,
    __tuple_impl_ce5d,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_GetValue_Lambda {
    pub this_: *const MapImpl_Lambda_e246,
    pub v: *const tuple_cefd,
}

pub type MapImpl_Lambda_3383_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_aabef<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_f1ee,
    __tuple_impl_69ad,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_GetValue_Lambda_72_4b6f1<Mapper, Inner0, T, U, V = __Cr_vector_a38e9<T, allocator<T>>> {
    pub this_: *const internal_MapImpl_1f82f<Mapper, Inner0, T, U, V>,
    pub v: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImpl_fn_Domain_Value_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImpl_fn_fb3d_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
    Value,
    list_CopyableAny,
>;

pub type MapImpl_Lambda_5faa_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
    ValType,
    variant_09ab,
>;

pub type MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda =
    internal_MapImpl_GetValue_Lambda_72_4b6f1<ArbitraryJsonPrimitive_Lambda<bool>, ArbitraryImpl_bool, Value, bool>;

pub type MapImpl_Lambda_e38c_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
    ValType,
    __Cr_tuple_39ed7<usize>,
>;

pub type MapImpl_Lambda_06ff_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    ArbitraryBytes_Lambda<u8>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u8,
    variant_i8_ElementOfImplCorpusType,
    vector_JsType,
>;

pub type MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda =
    internal_MapImpl_GetValue_Lambda_72_4b6f1<ArbitraryJsonPrimitive_Lambda<f64>, ArbitraryImpl_f64, Value, f64>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 =
    internal_MapImpl_GetValue_Lambda_72_4b6f1<ArbitraryBytes_Lambda<u8>, InRangeImpl<i8>, u8, i8, vector_JsType>;

pub type MapImpl_fn_9d1d_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    Value,
    list_tuple_string_CopyableAny,
>;

pub type MapImpl_Lambda_4042_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_aabef<
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    SubType,
    variant_00fe,
    bool,
>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa =
    internal_MapImpl_GetValue_Lambda_72_4b6f1<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
    ArbitraryImpl_string,
    Value,
    basic_string<i8>,
>;

pub type MapImpl_Lambda_1679_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    ArbitraryFlags_Lambda_54,
    OneOfImpl_9ab7,
    Flags<i32>,
    variant_ExitCodeT_SignalT,
>;

pub type MapImpl_Lambda_3ac6_GetValue_Lambda = internal_MapImpl_GetValue_Lambda_72_4b6f1<
    ArbitraryBytes_Lambda<u16>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u16,
    variant_i8_ElementOfImplCorpusType,
>;

pub type MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda =
    internal_MapImpl_GetValue_Lambda_72_4b6f1<ArbitraryBinopStructure_Lambda, InRangeImpl<i32>, bool, i32, vector_bool>;

impl MapImpl_Lambda_ArbitraryImpl_bool_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_25085(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryJsonPrimitive_Lambda::<bool>::call_bool_ref(
            ret,
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_bool_bool::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl_bool>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_bool_bool,
                *__Cr_get_T_1094_2d401::<bool>((*this).v),
            ),
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_3b2e5(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryJsonPrimitive_Lambda::<f64>::call(
            ret,
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_f64_f64::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_f64_f64,
                *__Cr_get_T_1094_2d401::<f64>((*this).v),
            ),
        );
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_ec5ab(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ArbitraryJsonPrimitive_Lambda::<basic_string<i8>>::call_string_ref(
                ret,
                &raw const (*(*this).this_).mapper_,
                {
                    ContainerOfImplBase_80f1::GetValue_string_ref(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<ArbitraryImpl_string>(&raw const (*(*this).this_).inner_)
                            as *const ContainerOfImplBase_80f1,
                        __Cr_get_T_1094_2d401::<basic_string<i8>>((*this).v),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl MapImpl_Lambda_1679_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_820e2(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Flags<i32> {
        ArbitraryFlags_Lambda_54::call_Flag(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_9ab7::GetValue_variant_Flag_Flag_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>(&raw const (*(*this).this_).inner_),
                __Cr_get_T_1094_2d401::<variant_ExitCodeT_SignalT>((*this).v),
            ),
        )
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_e23fa {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_04f2b(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u16 {
        ArbitraryBytes_Lambda::<u16>::local_call_i8_ref_const_1ec20(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i8>>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_InRangeImpl_i8_i8,
                *__Cr_get_T_1094_2d401::<i8>((*this).v),
            ),
        )
    }
}

impl internal_MapImpl_Lambda_InRangeImpl_i8_GetValue_Lambda_72_b29e8 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_7c9f0(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u8 {
        ArbitraryBytes_Lambda::<u8>::local_call_i8_ref_const_e8a33(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i8_i8::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i8>>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_InRangeImpl_i8_i8,
                *__Cr_get_T_1094_2d401::<i8>((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_3ac6_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_83443(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u16 {
        ArbitraryBytes_Lambda::<u16>::local_call_i8_ref_const_1ec20(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue_variant_i8_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>(&raw const (*(*this).this_).inner_),
                __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_06ff_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_c32e1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u8 {
        ArbitraryBytes_Lambda::<u8>::local_call_i8_ref_const_e8a33(
            &raw const (*(*this).this_).mapper_,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetValue_variant_i8_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>(&raw const (*(*this).this_).inner_),
                __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_abfbc(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        ArbitraryBinopStructure_Lambda::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_InRangeImpl_i32_i32::GetValue(
                __Cr_get_T_1094_2d401::<InRangeImpl<i32>>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_InRangeImpl_i32_i32,
                *__Cr_get_T_1094_2d401::<i32>((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_e246_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_2a2c(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
        I_6: integral_constant<usize>,
        I_7: integral_constant<usize>,
        I_8: integral_constant<usize>,
        I_9: integral_constant<usize>,
        I_10: integral_constant<usize>,
        I_11: integral_constant<usize>,
        I_12: integral_constant<usize>,
        I_13: integral_constant<usize>,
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_270ae(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        internal_no_adl_ConstructorOf_Lambda_1075_c851b::<AggregateOfImpl_NumType_1_7ad2>::call_NumType(
            &raw const (*(*this).this_).mapper_,
            AggregateOfImpl_NumType_1_7ad2::GetValue_tuple_ElementOfImplCorpusType_ref(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>(&raw const (*(*this).this_).inner_),
                __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<usize>>((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_8872_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_1306(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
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
            MapImpl_Lambda_InRangeImpl_i32::GetValue_tuple_i32_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) -> RefType {
        ConstructorOf_RefType_d3ff_Lambda::call_7cf8(
            &raw const (*(*this).this_).mapper_,
            VariantOfImpl_53a7::GetValue_variant_ElementOfImplCorpusType_u32_ref(
                get_0_1319(&raw const (*(*this).this_).inner_),
                get_0_e12d((*this).v),
            ),
            ElementOfImpl_SharedFlag::internal_GetValue_ElementOfImplCorpusType_const_b261d(
                get_1_6275(&raw const (*(*this).this_).inner_),
                *get_1_f527((*this).v),
            ),
            <ElementOfImpl<Nullability>>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
                get_2_8a2d(&raw const (*(*this).this_).inner_),
                *get_2_b0b8((*this).v),
            ),
        )
    }
}

impl MapImpl_Lambda_4042_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_0635(
        ret: *mut SubType,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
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
                &mut OneOfImpl_bebd::GetValue_variant_ElementOfImplCorpusType_u32_ref(
                    get_2_fa6f(&raw const (*(*this).this_).inner_),
                    get_2_9c2a((*this).v),
                ),
            );
        }
    }
}

impl MapImpl_Lambda_5faa_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_bec7f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        internal_no_adl_ConstructorOf_Lambda_1075_c851b::<VariantOfImpl_8c94>::call_variant_NumType_RefType(
            &raw const (*(*this).this_).mapper_,
            &mut VariantOfImpl_8c94::GetValue(
                __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>(&raw const (*(*this).this_).inner_),
                __Cr_get_T_1094_2d401::<variant_09ab>((*this).v),
            ),
        )
    }
}

impl MapImpl_fn_9d1d_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_19ee7(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, map_string_Value);
            rt::known((*(*this).this_).mapper_)(ret, {
                ContainerOfImplBase_7ef9::GetValue_list_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>(
                        &raw const (*(*this).this_).inner_,
                    ) as *const ContainerOfImplBase_7ef9,
                    __Cr_get_T_1094_2d401::<list_tuple_string_CopyableAny>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_fb3d_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_45c07(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_vector_Value_e452e);
            rt::known((*(*this).this_).mapper_)(ret, {
                ContainerOfImplBase_69ee::internal_GetValue_list_CopyableAny_ref_const_06e35(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>(
                        &raw const (*(*this).this_).inner_,
                    ) as *const ContainerOfImplBase_69ee,
                    __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_Domain_Value_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_72_63a72(
        ret: *mut basic_string<i8>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, Value);
            rt::known((*(*this).this_).mapper_)(ret, {
                Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<Domain<Value>>(&raw const (*(*this).this_).inner_),
                    __Cr_get_T_1094_2d401::<CopyableAny>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> internal_MapImpl_1f82f<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn internal_FromValue_T_const_3b5e9(
        this: *const Self,
        p1: *const T,
    ) -> __Cr_optional_695cf<
        __Cr_tuple_39ed7<U>,
        __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<U>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<U>>>,
    > {
        __Cr_optional_695cf::<
            __Cr_tuple_39ed7<U>,
            __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<U>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<U>>>,
        >::__Cr_new_nullopt_t_5c5bd(nullopt)
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_MappedPrinter_895f1<Mapper, Inner0> {
        internal_MappedPrinter_895f1::<Mapper, Inner0> {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> internal_MapImpl_1f82f<Mapper, Inner0, T, U> {
    #[inline]
    pub unsafe fn internal_FromValue_T_const_d48f3(
        ret: *mut __Cr_optional_695cf<
            __Cr_tuple_39ed7<U>,
            __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<U>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<U>>,
            >,
        >,
        this: *const Self,
        p1: *const T,
    ) {
        *ret = __Cr_optional_695cf::<
            __Cr_tuple_39ed7<U>,
            __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<U>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<U>>,
            >,
        >::__Cr_new_nullopt_t_77985(nullopt);
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>
{
    #[inline]
    pub unsafe fn FromValue(
        this: *const Self,
        p1: *const T,
    ) -> __Cr_optional_695cf<
        __Cr_tuple_5e5fd<U, V, W, X>,
        __Cr___optional_move_base_2a4f5<
            __Cr_tuple_5e5fd<U, V, W, X>,
            __Cr___optional_copy_base_def05<__Cr_tuple_5e5fd<U, V, W, X>>,
        >,
    > {
        __Cr_optional_695cf::<
            __Cr_tuple_5e5fd<U, V, W, X>,
            __Cr___optional_move_base_2a4f5<
                __Cr_tuple_5e5fd<U, V, W, X>,
                __Cr___optional_copy_base_def05<__Cr_tuple_5e5fd<U, V, W, X>>,
            >,
        >::__Cr_new_nullopt_t_5c5bd(nullopt)
    }

    #[inline]
    pub unsafe fn GetPrinter(
        this: *const Self,
    ) -> internal_MappedPrinter_39d97<
        internal_no_adl_ConstructorOf_Lambda_1075_bcd37<T, Inner0, Inner1, Inner2>,
        Inner0,
        Inner1,
        Inner2,
        Y,
    > {
        internal_MappedPrinter_39d97::<
            internal_no_adl_ConstructorOf_Lambda_1075_bcd37<T, Inner0, Inner1, Inner2>,
            Inner0,
            Inner1,
            Inner2,
            Y,
        > {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: (*this).map_function_name_,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_ValidateCorpusValue_Lambda_95_f547f<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    V = ElementOfImplCorpusType,
    W = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    X = __tuple_impl_ce81,
    Y = __tuple_impl_5c39,
> {
    pub result: *mut Status,
    pub this_: *const internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub corpus_value: *const __Cr_tuple_5e5fd<U, V, W, X>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type MapImpl_Lambda_8872_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_f547f<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    FuzzBinopOp,
    i32,
    i32,
    __Cr_tuple_39ed7<i32>,
    __tuple_impl_8225,
    __tuple_impl_ce5d,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
    pub result: *mut Status,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

pub type MapImpl_Lambda_3383_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_f547f<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_f1ee,
    __tuple_impl_69ad,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    Mapper,
    Inner0,
    T,
    U,
    V = __Cr_vector_a38e9<T, allocator<T>>,
> {
    pub result: *mut Status,
    pub this_: *const internal_MapImpl_1f82f<Mapper, Inner0, T, U, V>,
    pub corpus_value: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImpl_fn_fb3d_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
    SequenceContainerOfImpl_vector_Value_Domain_Value,
    Value,
    list_CopyableAny,
>;

pub type MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    VariantOfImpl_8c94,
    ValType,
    variant_09ab,
>;

pub type MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryJsonPrimitive_Lambda<bool>,
        ArbitraryImpl_bool,
        Value,
        bool,
    >;

pub type MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    AggregateOfImpl_NumType_1_7ad2,
    ValType,
    __Cr_tuple_39ed7<usize>,
>;

pub type MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    ArbitraryBytes_Lambda<u8>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u8,
    variant_i8_ElementOfImplCorpusType,
    vector_JsType,
>;

pub type MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryJsonPrimitive_Lambda<f64>,
        ArbitraryImpl_f64,
        Value,
        f64,
    >;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_d5534 =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryBytes_Lambda<u8>,
        InRangeImpl<i8>,
        u8,
        i8,
        vector_JsType,
    >;

pub type MapImpl_fn_9d1d_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    Option<unsafe fn(*mut Value, *const map_string_Value)>,
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    Value,
    list_tuple_string_CopyableAny,
>;

pub type MapImpl_Lambda_4042_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_f547f<
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    SubType,
    variant_00fe,
    bool,
>;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_95_47a11 =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<ArbitraryBytes_Lambda<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
        ArbitraryImpl_string,
        Value,
        basic_string<i8>,
    >;

pub type MapImpl_Lambda_1679_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    ArbitraryFlags_Lambda_54,
    OneOfImpl_9ab7,
    Flags<i32>,
    variant_ExitCodeT_SignalT,
>;

pub type MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda = internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
    ArbitraryBytes_Lambda<u16>,
    OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    u16,
    variant_i8_ElementOfImplCorpusType,
>;

pub type MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryBinopStructure_Lambda,
        InRangeImpl<i32>,
        bool,
        i32,
        vector_bool,
    >;

impl MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_159ea(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_ed014(&MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_2c17a(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_f2e1b(&MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_4798a(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_50d8c(&MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

impl MapImpl_Lambda_1679_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_e4efd(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_f284a(
            &MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl<T: Copy>
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryBytes_Lambda<T>,
        InRangeImpl<i8>,
        T,
        i8,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_95_66bcd(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37::<
            ArbitraryBytes_Lambda<T>,
            InRangeImpl<i8>,
            T,
            i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::internal_call_const_54a29(&internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37::<
            ArbitraryBytes_Lambda<T>,
            InRangeImpl<i8>,
            T,
            i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        });
    }
}

impl<T: Copy>
    internal_MapImpl_ValidateCorpusValue_Lambda_95_ba265<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        T,
        variant_i8_ElementOfImplCorpusType,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_const_95_7f293(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::internal_call_const_598ab(&internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37::<
            ArbitraryBytes_Lambda<T>,
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
            T,
            variant_i8_ElementOfImplCorpusType,
            __Cr_vector_a38e9<T, allocator<T>>,
        > {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        });
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_68dac(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_fe633(&MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

impl MapImpl_Lambda_e246_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_c3b0(
        this: *const Self,
        mut I: integral_constant<usize>,
        mut I_2: integral_constant<usize>,
        mut I_3: integral_constant<usize>,
        mut I_4: integral_constant<usize>,
        mut I_5: integral_constant<usize>,
        mut I_6: integral_constant<usize>,
        mut I_7: integral_constant<usize>,
        mut I_8: integral_constant<usize>,
        mut I_9: integral_constant<usize>,
        mut I_10: integral_constant<usize>,
        mut I_11: integral_constant<usize>,
        mut I_12: integral_constant<usize>,
        mut I_13: integral_constant<usize>,
    ) {
        let t_1 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_bc8a4(&raw const t_1);
        let t_2 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_00325(&raw const t_2);
        let t_3 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_3,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_4f2b7(&raw const t_3);
        let t_4 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_4,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_86f88(&raw const t_4);
        let t_5 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_5,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_b36c0(&raw const t_5);
        let t_6 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_6,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_6286e(&raw const t_6);
        let t_7 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_7,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_4dc5c(&raw const t_7);
        let t_8 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_8,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_7fc7b(&raw const t_8);
        let t_9 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_9,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_65357(&raw const t_9);
        let t_10 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_10,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_907e2(&raw const t_10);
        let t_11 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_11,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_5516d(&raw const t_11);
        let t_12 = internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
            result: (*this).result,
            I: &raw mut I_12,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_44844(&raw const t_12);
        internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d::internal_call_const_4cc5b(
            &internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_2e349(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_8afc3(
            &MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_Lambda_8872_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_6e81(
        this: *const Self,
        mut I: integral_constant<usize>,
        mut I_2: integral_constant<usize>,
        mut I_3: integral_constant<usize>,
    ) {
        let t_1 = MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda::internal_call_const_df24e(&raw const t_1);
        let t_2 = MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda {
            result: (*this).result,
            I: &raw mut I_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda::internal_call_const_80c36(&raw const t_2);
        MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda::internal_call_const_e0851(
            &MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_Lambda_3383_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_5f83(
        this: *const Self,
        mut I: integral_constant<usize>,
        mut I_2: integral_constant<usize>,
        mut I_3: integral_constant<usize>,
    ) {
        let t_1 = MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda::internal_call_const_953f3(&raw const t_1);
        let t_2 = MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda {
            result: (*this).result,
            I: &raw mut I_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda::internal_call_const_41125(&raw const t_2);
        MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda::internal_call_const_676a7(
            &MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_Lambda_4042_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_16fe(
        this: *const Self,
        mut I: integral_constant<usize>,
        mut I_2: integral_constant<usize>,
        mut I_3: integral_constant<usize>,
    ) {
        let t_1 = MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda {
            result: (*this).result,
            I: &raw mut I,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda::internal_call_const_039f6(&raw const t_1);
        let t_2 = MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda {
            result: (*this).result,
            I: &raw mut I_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda::internal_call_const_aee63(&raw const t_2);
        MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda::internal_call_const_60e7d(
            &MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda {
                result: (*this).result,
                I: &raw mut I_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_5d5df(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_4af26(
            &MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_fn_9d1d_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_ba4ea(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_73e3e(
            &MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_fn_fb3d_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_83d29(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_339a6(
            &MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
                result: (*this).result,
                I: &raw mut I,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_95_e28ba(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_9d244(&MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_8e845<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    V = ElementOfImplCorpusType,
    W = __Cr_variant_38731<
        ElementOfImplCorpusType,
        u32,
        __variant_detail___union_39f7b<0, ElementOfImplCorpusType, u32, 1, 2>,
    >,
    X = __tuple_impl_ce81,
    Y = __tuple_impl_5c39,
> {
    pub result: *mut Status,
    pub I: *mut integral_constant<usize>,
    pub this_: *const internal_MapImpl_96d37<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub corpus_value: *const __Cr_tuple_5e5fd<U, V, W, X>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_8e845<
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImpl_Lambda_InRangeImpl_i32,
        FuzzBinopOp,
        i32,
        i32,
        __Cr_tuple_39ed7<i32>,
        __tuple_impl_8225,
        __tuple_impl_ce5d,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
    pub result: *mut Status,
    pub I: *mut integral_constant<usize>,
    pub this_: *const MapImpl_Lambda_e246,
    pub corpus_value: *const tuple_cefd,
}

pub type MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_8e845<
        VariantOfImpl_53a7,
        ElementOfImpl_SharedFlag,
        ElementOfImpl<Nullability>,
        RefType,
        variant_ElementOfImplCorpusType_u32,
        usize,
        usize,
        __tuple_impl_f1ee,
        __tuple_impl_69ad,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
    Mapper,
    Inner0,
    T,
    U,
    V = __Cr_vector_a38e9<T, allocator<T>>,
> {
    pub result: *mut Status,
    pub I: *mut integral_constant<usize>,
    pub this_: *const internal_MapImpl_1f82f<Mapper, Inner0, T, U, V>,
    pub corpus_value: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
        Domain<Value>,
        basic_string<i8>,
        CopyableAny,
    >;

pub type MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        Option<unsafe fn(*mut Value, *const __Cr_vector_Value_e452e)>,
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        Value,
        list_CopyableAny,
    >;

pub type MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
        VariantOfImpl_8c94,
        ValType,
        variant_09ab,
    >;

pub type MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryJsonPrimitive_Lambda<bool>,
        ArbitraryImpl_bool,
        Value,
        bool,
    >;

pub type MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
        AggregateOfImpl_NumType_1_7ad2,
        ValType,
        __Cr_tuple_39ed7<usize>,
    >;

pub type MapImpl_Lambda_06ff_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<u8>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        u8,
        variant_i8_ElementOfImplCorpusType,
        vector_JsType,
    >;

pub type MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryJsonPrimitive_Lambda<f64>,
        ArbitraryImpl_f64,
        Value,
        f64,
    >;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_9bb15 =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<u8>,
        InRangeImpl<i8>,
        u8,
        i8,
        vector_JsType,
    >;

pub type MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        Option<unsafe fn(*mut Value, *const map_string_Value)>,
        AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
        Value,
        list_tuple_string_CopyableAny,
    >;

pub type MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_8e845<
        VariantOfImpl_fd79,
        ArbitraryImpl_bool,
        OneOfImpl_bebd,
        SubType,
        variant_00fe,
        bool,
    >;

pub type internal_MapImpl_Lambda_InRangeImpl_i8_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda_97_aebca =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<u16>,
        InRangeImpl<i8>,
        u16,
        i8,
    >;

pub type MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryJsonPrimitive_Lambda<basic_string<i8>>,
        ArbitraryImpl_string,
        Value,
        basic_string<i8>,
    >;

pub type MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryFlags_Lambda_54,
        OneOfImpl_9ab7,
        Flags<i32>,
        variant_ExitCodeT_SignalT,
    >;

pub type MapImpl_Lambda_3ac6_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<u16>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        u16,
        variant_i8_ElementOfImplCorpusType,
    >;

pub type MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBinopStructure_Lambda,
        InRangeImpl<i32>,
        bool,
        i32,
        vector_bool,
    >;

impl MapImpl_Lambda_ArbitraryImpl_bool_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_ed014(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_bool::ValidateCorpusValue(
            &raw mut s,
            __Cr_get_T_1094_2d401::<ArbitraryImpl_bool>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<bool>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_f64_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_f2e1b(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl_f64::ValidateCorpusValue(
            &raw mut s,
            __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<f64>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_ArbitraryImpl_string_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_50d8c(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_80f1::internal_ValidateCorpusValue_string_ref_const_1121f(
            &raw mut s,
            __Cr_get_T_1094_2d401::<ArbitraryImpl_string>(&raw const (*(*this).this_).inner_)
                as *const ContainerOfImplBase_80f1,
            __Cr_get_T_1094_2d401::<basic_string<i8>>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_1679_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_f284a(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_9ab7::ValidateCorpusValue_variant_Flag_Flag_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<variant_ExitCodeT_SignalT>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl<T: Copy>
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<T>,
        InRangeImpl<i8>,
        T,
        i8,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_const_54a29(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<i8>::ValidateCorpusValue(
            &raw mut s,
            __Cr_get_T_1094_2d401::<InRangeImpl<i8>>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<i8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl<T: Copy>
    internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_5ff37<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        T,
        variant_i8_ElementOfImplCorpusType,
        __Cr_vector_a38e9<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn internal_call_const_598ab(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::ValidateCorpusValue_variant_i8_ElementOfImplCorpusType_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_InRangeImpl_i32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_fe633(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<i32>::ValidateCorpusValue_i32_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<InRangeImpl<i32>>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<i32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl internal_MapImpl_ValidateCorpusValue_Lambda_call_Lambda_97_a9e1d {
    #[inline]
    pub unsafe fn internal_call_const_bc8a4(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_4f2b7(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<u8>::ValidateCorpusValue_u8_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_4cc5b(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_5516d(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_00325(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_4dc5c(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<u8>::ValidateCorpusValue_u8_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_44844(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_6286e(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_907e2(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<u8>::ValidateCorpusValue_u8_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_b36c0(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_65357(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_86f88(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<u8>::ValidateCorpusValue_u8_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_7fc7b(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<u8>::ValidateCorpusValue_u8_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_e38c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_8afc3(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        AggregateOfImpl_NumType_1_7ad2::ValidateCorpusValue_tuple_ElementOfImplCorpusType_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<usize>>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_8872_ValidateCorpusValue_Lambda_call_6e81_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_e0851(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        MapImpl_Lambda_InRangeImpl_i32::ValidateCorpusValue_tuple_i32_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_df24e(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<i32>::ValidateCorpusValue_i32_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_80c36(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        InRangeImpl::<i32>::ValidateCorpusValue_i32_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_3383_ValidateCorpusValue_Lambda_call_5f83_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_953f3(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        VariantOfImpl_53a7::ValidateCorpusValue_variant_ElementOfImplCorpusType_u32_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_41125(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImpl_SharedFlag::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_676a7(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <ElementOfImpl<Nullability>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
    }
}

impl MapImpl_Lambda_4042_ValidateCorpusValue_Lambda_call_16fe_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_aee63(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_039f6(this: *const Self) {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_const_60e7d(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        OneOfImpl_bebd::ValidateCorpusValue_variant_ElementOfImplCorpusType_u32_ref(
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_Lambda_5faa_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_4af26(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        VariantOfImpl_8c94::ValidateCorpusValue(
            &raw mut s,
            __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<variant_09ab>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_9d1d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_73e3e(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_7ef9::ValidateCorpusValue_list_tuple_string_CopyableAny_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>(
                &raw const (*(*this).this_).inner_,
            ) as *const ContainerOfImplBase_7ef9,
            __Cr_get_T_1094_2d401::<list_tuple_string_CopyableAny>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_fb3d_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_339a6(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ContainerOfImplBase_69ee::internal_ValidateCorpusValue_list_CopyableAny_ref_const_0ee33(
            &raw mut s,
            __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>(
                &raw const (*(*this).this_).inner_,
            ) as *const ContainerOfImplBase_69ee,
            __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

impl MapImpl_fn_Domain_Value_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_9d244(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            __Cr_get_T_1094_2d401::<Domain<Value>>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<CopyableAny>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t_1, Status);
            Status::absl_op_assign_Status_ref_664f4((*this).result, {
                Prefix(
                    t_1.p(),
                    &raw const s,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size_: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub base: DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>, T, __Cr_tuple_39ed7<U>>,
    pub mapper_: Mapper,
    pub inv_mapper_: InvMapper,
    pub inner_: __Cr_tuple_39ed7<Inner0>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 =
    ReversibleMapImpl<ArbitraryFloat32_Lambda_277, ArbitraryFloat32_Lambda_279, ArbitraryImpl<u32>, Float32, u32>;

impl rt::Destroy for ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32) {
        ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32::internal_dtor_fafaf(this)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u_26fff(
        this: *mut Self,
        p1: *const Self,
    ) {
        DomainBase_4eac::ctor_DomainBase_4eac_ref(this as *mut DomainBase_4eac, p1 as *const DomainBase_4eac);
        __Cr_tuple_39ed7::<ArbitraryImpl<u32>>::ctor_tuple_ArbitraryImpl_u32_ref(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u_db631(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4eac) = DomainBase_4eac::new_DomainBase_4eac_ref(p1 as *mut DomainBase_4eac);
        (*this).inner_ = __Cr_tuple_39ed7::<ArbitraryImpl<u32>>::new_tuple_ArbitraryImpl_u32_ref(&raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_dtor_fafaf(this: *mut Self) {
        __Cr_tuple_39ed7::<ArbitraryImpl<u32>>::__Cr_dtor_c2bd5(&raw mut (*this).inner_);
        DomainBase_4eac::domain_implementor_dtor_d4e01(this as *mut DomainBase_4eac);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_Lambda_ArbitraryImpl_u32(
        this: *mut Self,
        mapper: ArbitraryFloat32_Lambda_277,
        inv_mapper: ArbitraryFloat32_Lambda_279,
        inner: *mut ArbitraryImpl<u32>,
    ) {
        *(this as *mut DomainBase_4eac) = DomainBase_4eac::domain_implementor_new_6d956();
        (*this).inner_ = __Cr_tuple_39ed7::<ArbitraryImpl<u32>>::new_ArbitraryImpl_u32_0(inner);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_05691(this: *mut Self, mut prng: BitGenRef) -> __Cr_tuple_39ed7<u32> {
        let mut seed =
            DomainBase_4eac::domain_implementor_MaybeGetRandomSeed_BitGenRef_a2a12(this as *mut DomainBase_4eac, prng);
        if seed.__Cr_to_bool_const_d0cc5() {
            return *optional_tuple_u32::__Cr_op_deref_6bdcb(&raw mut seed);
        }
        apply_Lambda_79a1(
            &mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut __Cr_tuple_39ed7<u32>,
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const __Cr_tuple_39ed7<u32>) -> Float32 {
        internal_ApplyIndex_1_Lambda_Lambda_54_44b30(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_a4b34(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_tuple_u32 {
        ParseWithDomainTuple_ArbitraryImpl_u32(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const __Cr_tuple_39ed7<u32>) {
        SerializeWithDomainTuple_ArbitraryImpl_u32(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const __Cr_tuple_39ed7<u32>) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_6c6c8(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: Float32) -> optional_tuple_u32 {
        let mut inner_v = invoke_Lambda_ref_Float32_ref(&raw const (*this).inv_mapper_, v);
        if !inner_v.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return optional_tuple_u32::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        internal_ApplyIndex_1_Lambda_Lambda_54_4e867(
            ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda {
                this_: this,
                inner_v: &raw mut inner_v,
                _of: std::marker::PhantomData,
            },
        )
    }
}

pub type ReversibleMapImpl_Lambda_Lambda_6b8c =
    ReversibleMapImpl<ArbitrarySimd_Lambda_651, ArbitrarySimd_Lambda_653, AggregateOfImpl_array_i32_4_0_8b08, Simd128>;

impl rt::Destroy for ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl_Lambda_Lambda_6b8c) {
        ReversibleMapImpl_Lambda_Lambda_6b8c::internal_dtor_e9d61(this)
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c {
    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_6b8c_ref_1d5b1(this: *mut Self, p1: *const Self) {
        DomainBase_4325::ctor_DomainBase_4325_ref(this as *mut DomainBase_4325, p1 as *const DomainBase_4325);
        __Cr_tuple_39ed7::<AggregateOfImpl_array_i32_4_0_8b08>::__Cr_ctor_tuple_471e_ref_c6f87(
            &raw mut (*this).inner_,
            &raw const (*p1).inner_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ReversibleMapImpl_Lambda_Lambda_6b8c_ref_e2d72(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4325) = DomainBase_4325::new_DomainBase_4325_ref(p1 as *mut DomainBase_4325);
        __Cr_tuple_39ed7::<AggregateOfImpl_array_i32_4_0_8b08>::__Cr_ctor_tuple_471e_ref_027d5(
            &raw mut (*this).inner_,
            &raw mut (*p1).inner_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_e9d61(this: *mut Self) {
        __Cr_tuple_39ed7::<AggregateOfImpl_array_i32_4_0_8b08>::__Cr_dtor_b7428(&raw mut (*this).inner_);
        DomainBase_4325::domain_implementor_dtor_cbdc7(this as *mut DomainBase_4325);
    }

    #[inline]
    pub unsafe fn ctor_Lambda_Lambda_AggregateOfImpl_array_i32_4_0_8b0(
        this: *mut Self,
        mapper: ArbitrarySimd_Lambda_651,
        inv_mapper: ArbitrarySimd_Lambda_653,
        inner: *mut AggregateOfImpl_array_i32_4_0_8b08,
    ) {
        *(this as *mut DomainBase_4325) = DomainBase_4325::domain_implementor_new_aaa6f();
        __Cr_tuple_39ed7::<AggregateOfImpl_array_i32_4_0_8b08>::ctor_ec7e(&raw mut (*this).inner_, inner);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_bf041(this: *mut Self, mut prng: BitGenRef) -> tuple_array_i32_4 {
        let mut seed =
            DomainBase_4325::domain_implementor_MaybeGetRandomSeed_BitGenRef_2dcad(this as *mut DomainBase_4325, prng);
        if __Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_to_bool_const_f2ef7(
            &raw const seed,
        ) {
            return *__Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_op_deref_6b635(&raw mut seed);
        }
        apply_Lambda_a112(
            &mut ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner_,
        )
    }

    #[inline]
    pub unsafe fn Mutate_tuple_array_i32_4_ref(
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
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn GetValue_tuple_array_i32_4_ref(this: *const Self, v: *const tuple_array_i32_4) -> Simd128 {
        internal_ApplyIndex_1_Lambda_Lambda_54_6a747(ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_6d90c(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
        ParseWithDomainTuple_4208(&raw const (*this).inner_, obj, 0)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_tuple_array_i32_4_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple_array_i32_4,
    ) {
        SerializeWithDomainTuple_bce0(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_tuple_array_i32_4_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_array_i32_4,
    ) {
        OkStatus(ret);
        let _result = rt::guard(ret);
        internal_ApplyIndex_1_Lambda_Lambda_54_70a3e(ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn FromValue_Simd128_ref(
        this: *const Self,
        v: Simd128,
    ) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
        let mut inner_v = invoke_Lambda_ref_Simd128_ref(&raw const (*this).inv_mapper_, v);
        if !__optional_storage_base_tuple_array_i32_4::__Cr_has_value_const_8f61d(
            &raw const inner_v.base.base.base.base.base,
        ) {
            return __Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        internal_ApplyIndex_1_Lambda_Lambda_54_18f9c(ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda {
            this_: this,
            inner_v: &raw mut inner_v,
            _of: std::marker::PhantomData,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Init_Lambda<Mapper, InvMapper, Inner0> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, InvMapper, Inner0)>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda =
    ReversibleMapImpl_Init_Lambda<ArbitraryFloat32_Lambda_277, ArbitraryFloat32_Lambda_279, ArbitraryImpl<u32>>;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda = ReversibleMapImpl_Init_Lambda<
    ArbitrarySimd_Lambda_651,
    ArbitrarySimd_Lambda_653,
    AggregateOfImpl_array_i32_4_0_8b08,
>;

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Init_Lambda {
    #[inline]
    pub unsafe fn call_ArbitraryImpl_u32(this: *const Self, inner: *mut ArbitraryImpl<u32>) -> __Cr_tuple_39ed7<u32> {
        __Cr_tuple_39ed7::<u32>::__Cr_new_T_617_7c417(ArbitraryImpl::<u32>::internal_Init_BitGenRef_ebc9d(
            inner,
            *(*this).prng,
        ))
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_Init_Lambda {
    #[inline]
    pub unsafe fn call_fecc(this: *const Self, inner: *mut AggregateOfImpl_array_i32_4_0_8b08) -> tuple_array_i32_4 {
        tuple_array_i32_4::__Cr_new_T_617_7c417(AggregateOfImpl_array_i32_4_0_8b08::internal_Init_BitGenRef_a90bf(
            inner,
            *(*this).prng,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_Mutate_Lambda<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub this_: *mut ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub val: *mut __Cr_tuple_39ed7<U>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Mutate_Lambda = ReversibleMapImpl_Mutate_Lambda<
    ArbitraryFloat32_Lambda_277,
    ArbitraryFloat32_Lambda_279,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_Mutate_Lambda = ReversibleMapImpl_Mutate_Lambda<
    ArbitrarySimd_Lambda_651,
    ArbitrarySimd_Lambda_653,
    AggregateOfImpl_array_i32_4_0_8b08,
    Simd128,
>;

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_145_53ed6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ArbitraryImpl::<u32>::Mutate_u32_ref(
            __Cr_get_T_1086_a7505::<ArbitraryImpl<u32>>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<u32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_145_b2ccf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        AggregateOfImpl_array_i32_4_0_8b08::Mutate_array_i32_4_ref(
            __Cr_get_T_1086_a7505::<AggregateOfImpl_array_i32_4_0_8b08>(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1086_a7505::<__Cr_array_b7f31<i32, 4>>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_GetValue_Lambda<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub v: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda = ReversibleMapImpl_GetValue_Lambda<
    ArbitraryFloat32_Lambda_277,
    ArbitraryFloat32_Lambda_279,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda = ReversibleMapImpl_GetValue_Lambda<
    ArbitrarySimd_Lambda_651,
    ArbitrarySimd_Lambda_653,
    AggregateOfImpl_array_i32_4_0_8b08,
    Simd128,
>;

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_153_db84b(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Float32 {
        ArbitraryFloat32_Lambda_277::call(
            &raw const (*(*this).this_).mapper_,
            DomainBase_ArbitraryImpl_u32_u32::GetValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_u32_u32,
                *__Cr_get_T_1094_2d401::<u32>((*this).v),
            ),
        )
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_153_45889(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Simd128 {
        ArbitrarySimd_Lambda_651::call(
            &raw const (*(*this).this_).mapper_,
            AggregateOfImpl_array_i32_4_0_8b08::GetValue_array_i32_4_ref(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>(&raw const (*(*this).this_).inner_),
                *__Cr_get_T_1094_2d401::<__Cr_array_b7f31<i32, 4>>((*this).v),
            ),
        )
    }
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy> ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U> {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_MappedPrinter_895f1<Mapper, Inner0> {
        internal_MappedPrinter_895f1::<Mapper, Inner0> {
            mapper: &raw const (*this).mapper_,
            inner: &raw const (*this).inner_,
            map_fn_name: basic_string_view::<i8, char_traits_i8>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_ValidateCorpusValue_Lambda<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub result: *mut Status,
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub corpus_value: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda =
    ReversibleMapImpl_ValidateCorpusValue_Lambda<
        ArbitraryFloat32_Lambda_277,
        ArbitraryFloat32_Lambda_279,
        ArbitraryImpl<u32>,
        Float32,
        u32,
    >;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda = ReversibleMapImpl_ValidateCorpusValue_Lambda<
    ArbitrarySimd_Lambda_651,
    ArbitrarySimd_Lambda_653,
    AggregateOfImpl_array_i32_4_0_8b08,
    Simd128,
>;

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_172_e0aef(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_5703d(&ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_172_506cc(
        this: *const Self,
        mut I: integral_constant<usize>,
    ) {
        ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda::internal_call_const_1cd59(&ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda { result: (*this).result, I: &raw mut I, this_: (*this).this_, corpus_value: (*this).corpus_value, _of: std::marker::PhantomData });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_ValidateCorpusValue_Lambda_call_Lambda<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub result: *mut Status,
    pub I: *mut integral_constant<usize>,
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub corpus_value: *const __Cr_tuple_39ed7<U>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    ReversibleMapImpl_ValidateCorpusValue_Lambda_call_Lambda<
        ArbitraryFloat32_Lambda_277,
        ArbitraryFloat32_Lambda_279,
        ArbitraryImpl<u32>,
        Float32,
        u32,
    >;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda =
    ReversibleMapImpl_ValidateCorpusValue_Lambda_call_Lambda<
        ArbitrarySimd_Lambda_651,
        ArbitrarySimd_Lambda_653,
        AggregateOfImpl_array_i32_4_0_8b08,
        Simd128,
    >;

impl
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda
{
    #[inline]
    pub unsafe fn internal_call_const_5703d(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ArbitraryImpl::<u32>::ValidateCorpusValue(
            &raw mut s,
            __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        if !Status::ok(&raw const s) {
            {
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4((*this).result, {
                    Prefix(
                        t_1.p(),
                        &raw const s,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Invalid value for ReversibleMap()-ed domain".as_ptr(),
                            __size_: 43,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_ValidateCorpusValue_Lambda_call_integral_constant_usize_0_Lambda {
    #[inline]
    pub unsafe fn internal_call_const_1cd59(this: *const Self) {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        AggregateOfImpl_array_i32_4_0_8b08::ValidateCorpusValue_array_i32_4_ref(
            &raw mut s,
            __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1094_2d401::<__Cr_array_b7f31<i32, 4>>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        if !Status::ok(&raw const s) {
            {
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4((*this).result, {
                    Prefix(
                        t_1.p(),
                        &raw const s,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Invalid value for ReversibleMap()-ed domain".as_ptr(),
                            __size_: 43,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t_1.live()
                });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl_FromValue_Lambda<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = __Cr_array_b7f31<JSV8BreakIterator_New_Type, 4>,
> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub inner_v: *mut __Cr_optional_695cf<
        __Cr_tuple_39ed7<U>,
        __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<U>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<U>>>,
    >,
    pub _of: std::marker::PhantomData<T>,
}

pub type ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda = ReversibleMapImpl_FromValue_Lambda<
    ArbitraryFloat32_Lambda_277,
    ArbitraryFloat32_Lambda_279,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda = ReversibleMapImpl_FromValue_Lambda<
    ArbitrarySimd_Lambda_651,
    ArbitrarySimd_Lambda_653,
    AggregateOfImpl_array_i32_4_0_8b08,
    Simd128,
>;

impl ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32_FromValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_191_634ff(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_u32 {
        let mut inner_corpus_vals = __Cr_tuple_39ed7::<__Cr_optional_15d95<u32>>::__Cr_new_T_617_7c417(
            DomainBase_ArbitraryImpl_u32_u32::FromValue(
                __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>(&raw const (*(*this).this_).inner_)
                    as *const DomainBase_ArbitraryImpl_u32_u32,
                *__Cr_get_T_1086_a7505::<u32>(optional_tuple_u32::__Cr_op_deref_6bdcb((*this).inner_v)),
            ),
        );
        let has_nullopt = !(*__Cr_get_T_1086_a7505::<__Cr_optional_15d95<u32>>(&raw mut inner_corpus_vals))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97();
        if has_nullopt {
            return optional_tuple_u32::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        optional_tuple_u32::__Cr_new_T_389_979e9(__Cr_tuple_39ed7::<u32>::__Cr_new_T_617_7c417(*__Cr_optional_15d95::<
            u32,
        >::__Cr_op_deref_cb595(
            __Cr_get_T_1086_a7505::<__Cr_optional_15d95<u32>>(&raw mut inner_corpus_vals),
        )))
    }
}

impl ReversibleMapImpl_Lambda_Lambda_6b8c_FromValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_191_d94da(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
        let mut inner_corpus_vals = __Cr_tuple_39ed7::<optional_array_i32_4>::__Cr_new_T_617_09985(
            &mut AggregateOfImpl_array_i32_4_0_8b08::FromValue_array_i32_4_ref(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>(&raw const (*(*this).this_).inner_),
                *__Cr_get_T_1086_a7505::<__Cr_array_b7f31<i32, 4>>(__Cr_optional_695cf::<
                    tuple_array_i32_4,
                    __optional_move_base_tuple_array_i32_4_1,
                >::__Cr_op_deref_6b635(
                    (*this).inner_v
                )),
            ),
        );
        let has_nullopt = !__optional_storage_base_array_i32_4::__Cr_has_value_const_8f61d(
            &raw const (*__Cr_get_T_1086_a7505::<optional_array_i32_4>(&raw mut inner_corpus_vals))
                .base
                .base
                .base
                .base
                .base,
        );
        if has_nullopt {
            return __Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_new_T_389_979e9(
            tuple_array_i32_4::__Cr_new_T_617_7c417(*optional_array_i32_4::__Cr_op_deref_de791(
                __Cr_get_T_1086_a7505::<optional_array_i32_4>(&raw mut inner_corpus_vals),
            )),
        )
    }
}

pub unsafe fn NamedMap_Lambda_1ce7(
    ret: *mut MapImpl_Lambda_e38c,
    name: basic_string_view<i8, char_traits_i8>,
    mapper: internal_no_adl_ConstructorOf_Lambda_1075_c851b<AggregateOfImpl_NumType_1_7ad2>,
    inner: *mut AggregateOfImpl_NumType_1_7ad2,
) {
    {
        rt::temp!(t_1, AggregateOfImpl_NumType_1_7ad2);
        MapImpl_Lambda_e38c::ctor_string_view_Lambda_AggregateOfImpl_NumType_1_7a(ret, name, mapper, {
            AggregateOfImpl_NumType_1_7ad2::internal_ctor_AggregateOfImpl_NumType_1_7ad2_ref_f6408(t_1.p(), inner);
            t_1.live()
        });
    }
}

pub unsafe fn NamedMap_Lambda_9382(
    ret: *mut MapImpl_Lambda_8872,
    name: basic_string_view<i8, char_traits_i8>,
    mapper: ConstructorOf_FuzzBinopOp_6c6f_Lambda,
    inner: *mut InRangeImpl<i32>,
    inner_4: *mut InRangeImpl<i32>,
    inner_5: *mut MapImpl_Lambda_InRangeImpl_i32,
) {
    {
        rt::temp!(t_1, InRangeImpl<i32>);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_3, MapImpl_Lambda_InRangeImpl_i32);
        MapImpl_Lambda_8872::ctor_string_view_Lambda_InRangeImpl_i32_InRangeImpl_(
            ret,
            name,
            mapper,
            {
                InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_1.p(), inner);
                t_1.live()
            },
            {
                InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), inner_4);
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
    name: basic_string_view<i8, char_traits_i8>,
    mapper: ConstructorOf_RefType_d3ff_Lambda,
    inner: *mut VariantOfImpl_53a7,
    inner_4: *mut ElementOfImpl_SharedFlag,
    inner_5: *mut ElementOfImpl<Nullability>,
) {
    {
        rt::temp!(t_1, VariantOfImpl_53a7);
        rt::temp!(t_2, ElementOfImpl_SharedFlag);
        rt::temp!(t_3, ElementOfImpl<Nullability>);
        MapImpl_Lambda_3383::ctor_string_view_Lambda_VariantOfImpl_53a7_ElementOf(
            ret,
            name,
            mapper,
            {
                VariantOfImpl_53a7::internal_ctor_VariantOfImpl_53a7_ref_32012(t_1.p(), inner);
                t_1.live()
            },
            {
                *t_2.p() = ElementOfImpl_SharedFlag::new_ElementOfImpl_SharedFlag_ref(inner_4);
                t_2.live()
            },
            {
                *t_3.p() = <ElementOfImpl<Nullability>>::new_ElementOfImpl_Nullability_ref(inner_5);
                t_3.live()
            },
        );
    }
}

pub unsafe fn NamedMap_Lambda_f65c(
    ret: *mut MapImpl_Lambda_4042,
    name: basic_string_view<i8, char_traits_i8>,
    mapper: ConstructorOf_SubType_ccc0_Lambda,
    inner: *mut VariantOfImpl_fd79,
    inner_4: *mut ArbitraryImpl_bool,
    inner_5: *mut OneOfImpl_bebd,
) {
    {
        rt::temp!(t_1, VariantOfImpl_fd79);
        rt::temp!(t_3, ArbitraryImpl_bool);
        rt::temp!(t_2, OneOfImpl_bebd);
        MapImpl_Lambda_4042::ctor_string_view_Lambda_VariantOfImpl_fd79_Arbitrary(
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
    name: basic_string_view<i8, char_traits_i8>,
    mapper: internal_no_adl_ConstructorOf_Lambda_1075_c851b<VariantOfImpl_8c94>,
    inner: *mut VariantOfImpl_8c94,
) {
    {
        rt::temp!(t_1, VariantOfImpl_8c94);
        MapImpl_Lambda_5faa::ctor_string_view_Lambda_VariantOfImpl_8c94(ret, name, mapper, {
            VariantOfImpl_8c94::internal_ctor_VariantOfImpl_8c94_ref_2c6f5(t_1.p(), inner);
            t_1.live()
        });
    }
}
