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
// From third_party/fuzztest/src/fuzztest/internal/registration.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec};
use crate::imports::{cerr, stderr};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_CopyableAny_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::{
    vector_CopyableAny, vector_FuzzBinopOp, vector_JsType, vector_Module, vector_i32, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_524292_524292_692d;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_WasmOpcode_ca5a, tuple_array_Simd128_4_a123, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_set_i32_set_i32, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string,
    tuple_vector_i32_i32,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF, FPrintF_string_string_string_i32_string,
};
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_181d, __tuple_impl_188b, __tuple_impl_3816, __tuple_impl_44ae, __tuple_impl_48a5, __tuple_impl_55a5,
    __tuple_impl_7b27, __tuple_impl_a0ce, __tuple_impl_bc82, __tuple_impl_d4b5, __tuple_impl_d6b7, __tuple_impl_d8fe,
    get_0_WasmOpcode_2125, get_0_WasmOpcode_5943, get_0_WasmOpcode_Float32_1094, get_0_WasmOpcode_Float32_Float32_1094,
    get_0_i32_i32_vector_u8_bool_1094, get_1_WasmOpcode_Float32_1094, get_1_WasmOpcode_Float32_Float32_1094,
    get_1_WasmOpcode_d378, get_1_WasmOpcode_e792, get_1_i32_i32_vector_u8_bool_1094, get_2_WasmOpcode_1d74,
    get_2_WasmOpcode_5758, get_2_WasmOpcode_Float32_Float32_1094, get_2_i32_i32_vector_u8_bool_1094,
    get_3_WasmOpcode_41f5, get_3_WasmOpcode_65ee, get_3_i32_i32_vector_u8_bool_1094, get_4_WasmOpcode_801e,
    get_5_WasmOpcode_60be, get_6_WasmOpcode_5668, get_7_WasmOpcode_2695, get_8_WasmOpcode_1fe7,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_WasmOpcode;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, Status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_string, TupleOf_16d9, TupleOf_20a3, TupleOf_5171, TupleOf_5da3, TupleOf_64ad, TupleOf_691a, TupleOf_6a69,
    TupleOf_6ddc, TupleOf_793c, TupleOf_7fab, TupleOf_ArbitraryImpl_string, TupleOf_InRangeImpl_i32,
    TupleOf_MapImpl_fn_Domain_Value, TupleOf_adfa, TupleOf_c1b0, TupleOf_dc8a, TupleOf_eacd, TupleOf_edb5,
    TupleOf_fba5,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_501d,
    AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58, AggregateOfImpl_array_Simd128_2_fa4c,
    AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915, AggregateOfImpl_array_u8_16_0_89f1,
    AggregateOfImpl_c116, AggregateOfImpl_daa3, AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7,
    AggregateOfImpl_tuple_i32_0_InRangeImpl_i32, AggregateOfImpl_tuple_string_0_4be0,
    AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_tuple_string};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_04c2, DomainBase_052d, DomainBase_0ac7, DomainBase_10e0, DomainBase_2360, DomainBase_2799,
    DomainBase_29c2, DomainBase_4868, DomainBase_49a0, DomainBase_58c0, DomainBase_7be0, DomainBase_7ff8,
    DomainBase_adc5, DomainBase_af1a, DomainBase_b87e, DomainBase_d879, DomainBase_dc40, DomainBase_e618,
    DomainBase_f3e1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    TypedDomainConcept, TypedDomainConcept_tuple_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImpl_fn_Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl_2538;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_2_Lambda_Lambda_54_6f1ef, internal_ApplyIndex_3_Lambda_Lambda_54_290fd,
    internal_ApplyIndex_4_Lambda_Lambda_54_026be, internal_ApplyIndex_4_Lambda_Lambda_54_8afdf,
    internal_ApplyIndex_9_Lambda_Lambda_54_b9740,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::print_mode;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, CustomPrinter, IntegralPrinter, internal_AutodetectTypePrinter_658_23bff,
    internal_AutodetectTypePrinter_658_46841, internal_AutodetectTypePrinter_658_ad147,
    internal_AutodetectTypePrinter_658_c09b9,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTestInfo {
    pub suite_name: basic_string<i8>,
    pub test_name: basic_string<i8>,
    pub file: basic_string<i8>,
    pub line: i32,
    pub uses_fixture: bool,
}

impl rt::Destroy for BasicTestInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTestInfo) { BasicTestInfo::dtor(this) }
}

impl BasicTestInfo {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_ref_4de5b(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).suite_name, &raw const (*p1).suite_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).test_name, &raw const (*p1).test_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_ref_c7ff6(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).suite_name, &raw mut (*p1).suite_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).test_name, &raw mut (*p1).test_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).file);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).test_name);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).suite_name);
    }
}

// Use base classes to progressively add members/behavior to the registerer
// object. This way we can statically assert that certain functions are called
// in the right order.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoFixture {
    pub _empty: u8,
}

/// Initial base class. No custom domain, no seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DefaultRegistrationBase_1f0cb<Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type DefaultRegistrationBase_i32_i32_vector_u8_bool =
    internal_DefaultRegistrationBase_1f0cb<i32, i32, vector_JsType, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DefaultRegistrationBase_f3897<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type DefaultRegistrationBase_i32_i32_vector_u8 = internal_DefaultRegistrationBase_f3897<i32, i32, vector_JsType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DefaultRegistrationBase_47789<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

pub type DefaultRegistrationBase_array_Simd128_4_85d3 =
    internal_DefaultRegistrationBase_1f0cb<__Cr_array_b7f31<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_DefaultRegistrationBase_3fa65<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type DefaultRegistrationBase_string_string =
    internal_DefaultRegistrationBase_3fa65<basic_string<i8>, basic_string<i8>>;

pub type DefaultRegistrationBase_string_Flags_vector_u8 =
    internal_DefaultRegistrationBase_f3897<basic_string<i8>, Flags<i32>, vector_JsType>;

pub type DefaultRegistrationBase_string_Flags_vector_u16 =
    internal_DefaultRegistrationBase_f3897<basic_string<i8>, Flags<i32>, vector_u16>;

pub type DefaultRegistrationBase_WasmOpcode_abb0 =
    internal_DefaultRegistrationBase_1f0cb<WasmOpcode, __Cr_array_b7f31<Simd128, 3>, i32, bool>;

pub type DefaultRegistrationBase_WasmOpcode_Float32_Float32 =
    internal_DefaultRegistrationBase_f3897<WasmOpcode, Float32, Float32>;

pub type DefaultRegistrationBase_WasmOpcode_6947 =
    internal_DefaultRegistrationBase_1f0cb<WasmOpcode, WasmOpcode, Simd128, vector_FuzzBinopOp>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_WasmOpcode_1186 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_WasmOpcode_065f {
    pub _empty: u8,
}

impl internal_DefaultRegistrationBase_47789<basic_string<i8>> {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut Domain_tuple_string, this: Self) {
        *ret = {
            rt::temp!(t_2, ArbitraryImpl_string);
            rt::temp!(t_1, AggregateOfImpl_tuple_string_0_cf4a);
            TupleOf_ArbitraryImpl_string(t_1.p(), {
                Arbitrary_string(t_2.p());
                t_2.live()
            });
            Domain_tuple_string::new_a3ca(t_1.live() as *mut DomainBase_7be0)
        };
    }
}

/// A custom domain was specified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RegistrationWithDomainsBase_e9ac9<Args0, Args1, Args2, Args3, T = __tuple_impl_bc82> {
    pub domains_: Domain<__Cr_tuple_78ba7<Args0, Args1, Args2, Args3, T>>,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3, T)>,
}

pub type RegistrationWithDomainsBase_i32_i32_vector_u8_bool =
    internal_RegistrationWithDomainsBase_e9ac9<i32, i32, vector_JsType, bool, __tuple_impl_48a5>;

impl rt::Destroy for RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::dtor::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_i32_i32_vector_u8_bool>::ctor_Domain_tuple_i32_i32_vector_u8_bool_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, T: Copy>
    internal_RegistrationWithDomainsBase_e9ac9<Args0, Args1, Args2, Args3, T>
{
    #[inline]
    pub unsafe fn dtor<U: Copy, V: Copy>(this: *mut Self) {
        Domain::<__Cr_tuple_78ba7<Args0, Args1, Args2, Args3, T>>::dtor::<U, V>(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<__Cr_tuple_78ba7<Args0, Args1, Args2, Args3, T>> {
        &raw const (*this).domains_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RegistrationWithDomainsBase_ef76f<Args0, Args1, Args2, T = __tuple_impl_d4b5> {
    pub domains_: Domain<__Cr_tuple_5e5fd<Args0, Args1, Args2, T>>,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, T)>,
}

pub type RegistrationWithDomainsBase_i32_i32_vector_u8 =
    internal_RegistrationWithDomainsBase_ef76f<i32, i32, vector_JsType>;

impl rt::Destroy for RegistrationWithDomainsBase_i32_i32_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_i32_i32_vector_u8) {
        RegistrationWithDomainsBase_i32_i32_vector_u8::dtor::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_i32_i32_vector_u8>::ctor_Domain_tuple_i32_i32_vector_u8_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy>
    internal_RegistrationWithDomainsBase_ef76f<Args0, Args1, Args2, T>
{
    #[inline]
    pub unsafe fn dtor<U: Copy, V: Copy>(this: *mut Self) {
        Domain::<__Cr_tuple_5e5fd<Args0, Args1, Args2, T>>::dtor::<U, V>(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<__Cr_tuple_5e5fd<Args0, Args1, Args2, T>> {
        &raw const (*this).domains_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RegistrationWithDomainsBase_d3725<Args0> {
    pub domains_: Domain<__Cr_tuple_39ed7<Args0>>,
    pub _of: std::marker::PhantomData<Args0>,
}

impl rt::Destroy for internal_RegistrationWithDomainsBase_d3725<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_RegistrationWithDomainsBase_d3725<i32>) {
        internal_RegistrationWithDomainsBase_d3725::<i32>::dtor::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(this)
    }
}

impl internal_RegistrationWithDomainsBase_d3725<i32> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<__Cr_tuple_39ed7<i32>>::ctor_Domain_tuple_i32_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl<Args0: Copy> internal_RegistrationWithDomainsBase_d3725<Args0> {
    #[inline]
    pub unsafe fn dtor<T: Copy, U: Copy>(this: *mut Self) {
        Domain::<__Cr_tuple_39ed7<Args0>>::dtor::<T, U>(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<__Cr_tuple_39ed7<Args0>> {
        &raw const (*this).domains_
    }
}

pub type RegistrationWithDomainsBase_array_Simd128_4_dfa1 =
    internal_RegistrationWithDomainsBase_e9ac9<__Cr_array_b7f31<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

impl rt::Destroy for RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1) {
        RegistrationWithDomainsBase_array_Simd128_4_dfa1::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(this)
    }
}

impl RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_array_Simd128_4_dfa1_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_array_Simd128_4_a123>::ctor_Domain_7d8e_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RegistrationWithDomainsBase_b6571<Args0, Args1, T = __tuple_impl_55a5> {
    pub domains_: Domain<__Cr_tuple_273e7<Args0, Args1, T>>,
    pub _of: std::marker::PhantomData<(Args0, Args1, T)>,
}

pub type RegistrationWithDomainsBase_set_i32_set_i32 =
    internal_RegistrationWithDomainsBase_b6571<set_i32, set_i32, __tuple_impl_d8fe>;

impl rt::Destroy for RegistrationWithDomainsBase_set_i32_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_set_i32_set_i32) {
        RegistrationWithDomainsBase_set_i32_set_i32::dtor::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(this)
    }
}

impl RegistrationWithDomainsBase_set_i32_set_i32 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_set_i32_set_i32_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_set_i32_set_i32>::ctor_Domain_tuple_set_i32_set_i32_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> internal_RegistrationWithDomainsBase_b6571<Args0, Args1, T> {
    #[inline]
    pub unsafe fn dtor<U: Copy, V: Copy>(this: *mut Self) {
        Domain::<__Cr_tuple_273e7<Args0, Args1, T>>::dtor::<U, V>(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<__Cr_tuple_273e7<Args0, Args1, T>> {
        &raw const (*this).domains_
    }
}

pub type RegistrationWithDomainsBase_string_string =
    internal_RegistrationWithDomainsBase_b6571<basic_string<i8>, basic_string<i8>, __tuple_impl_188b>;

impl rt::Destroy for RegistrationWithDomainsBase_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_string) {
        RegistrationWithDomainsBase_string_string::dtor::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(this)
    }
}

impl RegistrationWithDomainsBase_string_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_string_string>::ctor_Domain_tuple_string_string_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

pub type RegistrationWithDomainsBase_string_Flags_vector_u8 =
    internal_RegistrationWithDomainsBase_ef76f<basic_string<i8>, Flags<i32>, vector_JsType, __tuple_impl_a0ce>;

impl rt::Destroy for RegistrationWithDomainsBase_string_Flags_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_Flags_vector_u8) {
        RegistrationWithDomainsBase_string_Flags_vector_u8::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *const TypedDomainConcept<tuple_string_Flags_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_string_Flags_vector_u8_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_string_Flags_vector_u8>::ctor_Domain_tuple_string_Flags_vector_u8_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

pub type RegistrationWithDomainsBase_string_Flags_vector_u16 =
    internal_RegistrationWithDomainsBase_ef76f<basic_string<i8>, Flags<i32>, vector_u16, __tuple_impl_d6b7>;

impl rt::Destroy for RegistrationWithDomainsBase_string_Flags_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_Flags_vector_u16) {
        RegistrationWithDomainsBase_string_Flags_vector_u16::dtor::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *const TypedDomainConcept<tuple_string_Flags_vector_u16>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_string_Flags_vector_u16_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_string_Flags_vector_u16>::ctor_Domain_tuple_string_Flags_vector_u16_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl rt::Destroy for internal_RegistrationWithDomainsBase_d3725<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>) {
        internal_RegistrationWithDomainsBase_d3725::<basic_string<i8>>::dtor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl internal_RegistrationWithDomainsBase_d3725<basic_string<i8>> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_string_ref(this: *mut Self, p1: *mut Self) {
        Domain_tuple_string::ctor::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }
}

impl rt::Destroy for internal_RegistrationWithDomainsBase_b6571<vector_i32, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>) {
        <internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>>::dtor::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(this)
    }
}

impl internal_RegistrationWithDomainsBase_b6571<vector_i32, i32> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_vector_i32_i32_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_vector_i32_i32>::ctor_Domain_tuple_vector_i32_i32_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl rt::Destroy for internal_RegistrationWithDomainsBase_d3725<vector_Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_RegistrationWithDomainsBase_d3725<vector_Module>) {
        internal_RegistrationWithDomainsBase_d3725::<vector_Module>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl internal_RegistrationWithDomainsBase_d3725<vector_Module> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_vector_Module_ref(this: *mut Self, p1: *mut Self) {
        Domain::<__Cr_tuple_39ed7<vector_Module>>::ctor_Domain_tuple_vector_Module_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

impl rt::Destroy for internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>) {
        internal_RegistrationWithDomainsBase_d3725::<ModuleGraphSpec>::dtor::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_ModuleGraphSpec_ref(this: *mut Self, p1: *mut Self) {
        Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::ctor_Domain_tuple_ModuleGraphSpec_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

pub type RegistrationWithDomainsBase_WasmOpcode_dd45 =
    internal_RegistrationWithDomainsBase_e9ac9<WasmOpcode, __Cr_array_b7f31<Simd128, 3>, i32, bool, __tuple_impl_3816>;

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_dd45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_dd45) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_dd45 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_dd45_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_7741>::ctor_Domain_e303_ref(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }
}

pub type RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 =
    internal_RegistrationWithDomainsBase_ef76f<WasmOpcode, Float32, Float32, __tuple_impl_7b27>;

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::dtor::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_Float32_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_Float32_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

pub type RegistrationWithDomainsBase_WasmOpcode_Float32 =
    internal_RegistrationWithDomainsBase_b6571<WasmOpcode, Float32, __tuple_impl_44ae>;

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_Float32) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_ref(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_Float32>::ctor_Domain_tuple_WasmOpcode_Float32_ref(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }
}

pub type RegistrationWithDomainsBase_WasmOpcode_749c =
    internal_RegistrationWithDomainsBase_e9ac9<WasmOpcode, WasmOpcode, Simd128, vector_FuzzBinopOp, __tuple_impl_181d>;

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_749c {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_749c) {
        RegistrationWithDomainsBase_WasmOpcode_749c::dtor::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_749c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_ca5a>::ctor_Domain_5b9d_ref(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_4d8f {
    pub domains_: Domain<tuple_WasmOpcode_913c>,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_4d8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_4d8f) {
        RegistrationWithDomainsBase_WasmOpcode_4d8f::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_4d8f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_913c>::ctor_Domain_e5c6_ref(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Domain::<tuple_WasmOpcode_913c>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_913c>, BitGenRef) -> tuple_WasmOpcode_913c,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_913c>, *const CopyableAny) -> tuple_WasmOpcode_913c,
        >(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<tuple_WasmOpcode_913c> { &raw const (*this).domains_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_4194 {
    pub domains_: Domain<tuple_WasmOpcode_25df>,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_4194 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_4194) {
        RegistrationWithDomainsBase_WasmOpcode_4194::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_4194 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain::<tuple_WasmOpcode_25df>::ctor_Domain_38bd_ref(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Domain::<tuple_WasmOpcode_25df>::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_25df>, BitGenRef) -> tuple_WasmOpcode_25df,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_25df>, *const CopyableAny) -> tuple_WasmOpcode_25df,
        >(&raw mut (*this).domains_);
    }

    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain<tuple_WasmOpcode_25df> { &raw const (*this).domains_ }
}

/// Seeds were specified. It derived from the existing base to augment it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase<Base> {
    pub base: Base,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>::internal_dtor_fa775::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithSeedsBase_3f8a_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool_ref(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            p1 as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    ) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool_ref(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    RegistrationWithSeedsBase<internal_RegistrationWithDomainsBase_e9ac9<T, U, V, bool, W>>
{
    #[inline]
    pub unsafe fn internal_dtor_fa775<X: Copy, Y: Copy>(this: *mut Self) {
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        internal_RegistrationWithDomainsBase_e9ac9::<T, U, V, bool, W>::dtor::<X, Y>(
            this as *mut internal_RegistrationWithDomainsBase_e9ac9<T, U, V, bool, W>,
        );
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_dd45>::internal_dtor_fa775::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_dd45(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>::internal_dtor_c6d3b(this)
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithSeedsBase_37f5_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32_ref(this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32, p1 as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn internal_dtor_c6d3b(this: *mut Self) {
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::dtor::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
    }

    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32_ref(this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32, base);
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32>::internal_dtor_18fca(this)
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithSeedsBase_1e2f_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn internal_dtor_18fca(this: *mut Self) {
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_Float32::dtor::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32);
    }

    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_4194>::internal_dtor_85d6a(this)
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194> {
    #[inline]
    pub unsafe fn ctor_RegistrationWithSeedsBase_6c44_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_4194::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
        );
        (*this).seeds_ = vector_CopyableAny::__Cr_new_T_8c437(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn internal_dtor_85d6a(this: *mut Self) {
        vector_CopyableAny::__Cr_dtor_cd636(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_4194::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4194);
    }

    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_4194(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_4194,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_4194::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Registration_c20e7<Fixture, TargetFunction, Base> {
    pub test_info_: BasicTestInfo,
    pub target_function_: TargetFunction,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

pub type Registration_NoFixture_fn_fcce = internal_Registration_c20e7<
    NoFixture,
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    DefaultRegistrationBase_string_string,
>;

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> rt::Destroy
    for internal_Registration_c20e7<Fixture, TargetFunction, Base>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_Registration_c20e7<Fixture, TargetFunction, Base>) {
        internal_Registration_c20e7::<Fixture, TargetFunction, Base>::dtor(this)
    }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> internal_Registration_c20e7<Fixture, TargetFunction, Base> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: TargetFunction) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Registration_a6e4f<Fixture, TargetFunction, Base> {
    pub base: Base,
    pub test_info_: BasicTestInfo,
    pub target_function_: TargetFunction,
    pub _of: std::marker::PhantomData<Fixture>,
}

pub type Registration_NoFixture_fn_61b4 = internal_Registration_a6e4f<
    NoFixture,
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    RegistrationWithDomainsBase_string_string,
>;

impl rt::Destroy for Registration_NoFixture_fn_61b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_61b4) {
        Registration_NoFixture_fn_61b4::internal_dtor_1593d::<
            unsafe fn(*mut tuple_string_string, *mut TypedDomainConcept<tuple_string_string>, BitGenRef),
            unsafe fn(*mut tuple_string_string, *const TypedDomainConcept<tuple_string_string>, *const CopyableAny),
        >(this)
    }
}

impl<Fixture: Copy, TargetFunction: Copy, T: Copy, U: Copy, V: Copy>
    internal_Registration_a6e4f<Fixture, TargetFunction, internal_RegistrationWithDomainsBase_b6571<T, U, V>>
{
    #[inline]
    pub unsafe fn internal_dtor_1593d<W: Copy, X: Copy>(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        internal_RegistrationWithDomainsBase_b6571::<T, U, V>::dtor::<W, X>(
            this as *mut internal_RegistrationWithDomainsBase_b6571<T, U, V>,
        );
    }
}

pub type Registration_NoFixture_fn_d06d = internal_Registration_c20e7<
    NoFixture,
    Option<unsafe fn(*mut basic_string<i8>)>,
    internal_DefaultRegistrationBase_47789<basic_string<i8>>,
>;

pub type Registration_NoFixture_fn_3dd7 = internal_Registration_c20e7<
    NoFixture,
    Option<unsafe fn(*mut vector_i32, i32)>,
    internal_DefaultRegistrationBase_3fa65<vector_i32, i32>,
>;

pub type Registration_NoFixture_fn_204e = internal_Registration_a6e4f<
    NoFixture,
    Option<unsafe fn(*mut vector_i32, i32)>,
    internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>,
>;

impl rt::Destroy for Registration_NoFixture_fn_204e {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_204e) {
        Registration_NoFixture_fn_204e::internal_dtor_1593d::<
            unsafe fn(*mut tuple_vector_i32_i32, *mut TypedDomainConcept<tuple_vector_i32_i32>, BitGenRef),
            unsafe fn(*mut tuple_vector_i32_i32, *const TypedDomainConcept<tuple_vector_i32_i32>, *const CopyableAny),
        >(this)
    }
}

pub type Registration_JSONTest_member_0a94 =
    internal_Registration_c20e7<JSONTest, rt::MemberFn, internal_DefaultRegistrationBase_47789<basic_string<i8>>>;

pub type Registration_JSONTest_member_1aff =
    internal_Registration_a6e4f<JSONTest, rt::MemberFn, internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>>;

impl rt::Destroy for Registration_JSONTest_member_1aff {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_JSONTest_member_1aff) {
        Registration_JSONTest_member_1aff::internal_dtor_8d929::<
            unsafe fn(*mut __Cr_tuple_39ed7<basic_string<i8>>, *mut TypedDomainConcept_tuple_string, BitGenRef),
            unsafe fn(
                *mut __Cr_tuple_39ed7<basic_string<i8>>,
                *const TypedDomainConcept_tuple_string,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl<Fixture: Copy, T: Copy>
    internal_Registration_a6e4f<Fixture, rt::MemberFn, internal_RegistrationWithDomainsBase_d3725<T>>
{
    #[inline]
    pub unsafe fn internal_dtor_8d929<U: Copy, V: Copy>(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        internal_RegistrationWithDomainsBase_d3725::<T>::dtor::<U, V>(
            this as *mut internal_RegistrationWithDomainsBase_d3725<T>,
        );
    }
}

pub type Registration_bda9 = internal_Registration_c20e7<
    ModuleGraphFuzzTest,
    rt::MemberFn,
    internal_DefaultRegistrationBase_47789<ModuleGraphSpec>,
>;

pub type Registration_168e = internal_Registration_a6e4f<
    ModuleGraphFuzzTest,
    rt::MemberFn,
    internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>,
>;

impl rt::Destroy for Registration_168e {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_168e) {
        Registration_168e::internal_dtor_8d929::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<ModuleGraphSpec>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

pub type Registration_8b3c =
    internal_Registration_c20e7<RegExpOneByteTest, rt::MemberFn, DefaultRegistrationBase_string_Flags_vector_u8>;

pub type Registration_181a =
    internal_Registration_a6e4f<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase_string_Flags_vector_u8>;

impl rt::Destroy for Registration_181a {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_181a) {
        Registration_181a::internal_dtor_41b73::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u8,
                *const TypedDomainConcept<tuple_string_Flags_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    internal_Registration_a6e4f<Fixture, rt::MemberFn, internal_RegistrationWithDomainsBase_ef76f<T, U, V, W>>
{
    #[inline]
    pub unsafe fn internal_dtor_41b73<X: Copy, Y: Copy>(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        internal_RegistrationWithDomainsBase_ef76f::<T, U, V, W>::dtor::<X, Y>(
            this as *mut internal_RegistrationWithDomainsBase_ef76f<T, U, V, W>,
        );
    }
}

pub type Registration_e905 =
    internal_Registration_c20e7<RegExpTwoByteTest, rt::MemberFn, DefaultRegistrationBase_string_Flags_vector_u16>;

pub type Registration_a721 =
    internal_Registration_a6e4f<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase_string_Flags_vector_u16>;

impl rt::Destroy for Registration_a721 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_a721) {
        Registration_a721::internal_dtor_41b73::<
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *mut TypedDomainConcept<tuple_string_Flags_vector_u16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_string_Flags_vector_u16,
                *const TypedDomainConcept<tuple_string_Flags_vector_u16>,
                *const CopyableAny,
            ),
        >(this)
    }
}

pub type Registration_5488 = internal_Registration_c20e7<
    SafepointTableFuzzTest,
    rt::MemberFn,
    internal_DefaultRegistrationBase_3fa65<set_i32, set_i32>,
>;

pub type Registration_a9a6 =
    internal_Registration_a6e4f<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase_set_i32_set_i32>;

impl rt::Destroy for Registration_a9a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_a9a6) {
        Registration_a9a6::internal_dtor_1593d::<
            unsafe fn(*mut tuple_set_i32_set_i32, *mut TypedDomainConcept<tuple_set_i32_set_i32>, BitGenRef),
            unsafe fn(*mut tuple_set_i32_set_i32, *const TypedDomainConcept<tuple_set_i32_set_i32>, *const CopyableAny),
        >(this)
    }
}

pub type Registration_ec22 =
    internal_Registration_c20e7<SimplifiedLoweringFuzzTest, rt::MemberFn, internal_DefaultRegistrationBase_47789<i32>>;

pub type Registration_f95d = internal_Registration_a6e4f<
    SimplifiedLoweringFuzzTest,
    rt::MemberFn,
    internal_RegistrationWithDomainsBase_d3725<i32>,
>;

impl rt::Destroy for Registration_f95d {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_f95d) {
        Registration_f95d::internal_dtor_8d929::<
            unsafe fn(*mut TypedDomainConcept<__Cr_tuple_39ed7<i32>>, BitGenRef) -> __Cr_tuple_39ed7<i32>,
            unsafe fn(*const TypedDomainConcept<__Cr_tuple_39ed7<i32>>, *const CopyableAny) -> __Cr_tuple_39ed7<i32>,
        >(this)
    }
}

pub type Registration_b0f0 = internal_Registration_c20e7<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    internal_DefaultRegistrationBase_3fa65<WasmOpcode, Float32>,
>;

pub type Registration_97c5 = internal_Registration_a6e4f<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_Float32,
>;

impl rt::Destroy for Registration_97c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_97c5) {
        Registration_97c5::internal_dtor_1593d::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_Float32>, BitGenRef) -> tuple_WasmOpcode_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32,
        >(this)
    }
}

pub type Registration_236f = internal_Registration_a6e4f<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
>;

impl rt::Destroy for Registration_236f {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_236f) { Registration_236f::internal_dtor_bb7e9(this) }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn ctor_Registration_236f_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32>::ctor_RegistrationWithSeedsBase_1e2f_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>, p1 as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn internal_dtor_bb7e9(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32>::internal_dtor_18fca(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
        );
    }

    #[inline]
    pub unsafe fn ReportBadSeed_tuple_WasmOpcode_Float32_ref(
        this: *mut Self,
        seed: *const tuple_WasmOpcode_Float32,
        status: *const Status,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_string_string_string_i32_string(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_692d::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info_.suite_name,
                &raw const (*this).test_info_.test_name,
                &raw const (*this).test_info_.file,
                &raw const (*this).test_info_.line,
                {
                    Status::ToString(t_1.p(), status, status_to_string_mode::kDefault);
                    t_1.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            Registration_236f_ReportBadSeed_Lambda_185 { seed, first: true, _of: std::marker::PhantomData };
        internal_ApplyIndex_2_Lambda_Lambda_54_6f1ef(Registration_236f_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_const_tuple_WasmOpcode_Float32_1a378(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_Float32>,
    ) {
        let domains = RegistrationWithDomainsBase_WasmOpcode_Float32::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_Float32,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<tuple_WasmOpcode_Float32>::FromValue_tuple_WasmOpcode_Float32_ref(
                &raw mut corpus_value,
                domains,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const corpus_value,
            ) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Could not turn value into corpus type".as_ptr(),
                        __size_: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                Self::ReportBadSeed_tuple_WasmOpcode_Float32_ref(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<tuple_WasmOpcode_Float32>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_fe689(
                &raw mut status,
                domains,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                    &raw mut corpus_value,
                ),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed_tuple_WasmOpcode_Float32_ref(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back_CopyableAny_ref(
                &raw mut (*this).base.seeds_,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::ctor_Registration_236f_ref(ret, this);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__f1862(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32>::ctor_RegistrationWithSeedsBase_1e2f_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

pub type Registration_be76 = internal_Registration_c20e7<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_WasmOpcode_Float32_Float32,
>;

pub type Registration_3a70 = internal_Registration_a6e4f<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
>;

impl rt::Destroy for Registration_3a70 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_3a70) {
        Registration_3a70::internal_dtor_41b73::<
            unsafe fn(
                *mut TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                BitGenRef,
            ) -> tuple_WasmOpcode_Float32_Float32,
            unsafe fn(
                *const TypedDomainConcept<tuple_WasmOpcode_Float32_Float32>,
                *const CopyableAny,
            ) -> tuple_WasmOpcode_Float32_Float32,
        >(this)
    }
}

pub type Registration_93e9 = internal_Registration_a6e4f<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
>;

impl rt::Destroy for Registration_93e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_93e9) { Registration_93e9::internal_dtor_f91ff(this) }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn ctor_Registration_93e9_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>::ctor_RegistrationWithSeedsBase_37f5_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>, p1 as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn internal_dtor_f91ff(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>::internal_dtor_c6d3b(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
        );
    }

    #[inline]
    pub unsafe fn ReportBadSeed_tuple_WasmOpcode_Float32_Float32_ref(
        this: *mut Self,
        seed: *const tuple_WasmOpcode_Float32_Float32,
        status: *const Status,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_string_string_string_i32_string(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_692d::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info_.suite_name,
                &raw const (*this).test_info_.test_name,
                &raw const (*this).test_info_.file,
                &raw const (*this).test_info_.line,
                {
                    Status::ToString(t_1.p(), status, status_to_string_mode::kDefault);
                    t_1.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            Registration_93e9_ReportBadSeed_Lambda_185 { seed, first: true, _of: std::marker::PhantomData };
        internal_ApplyIndex_3_Lambda_Lambda_54_290fd(Registration_93e9_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_53df_68a67(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_Float32_Float32>,
    ) {
        let domains = RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<tuple_WasmOpcode_Float32_Float32>::FromValue_tuple_WasmOpcode_Float32_Float32_ref(
                &raw mut corpus_value,
                domains,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const corpus_value,
            ) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Could not turn value into corpus type".as_ptr(),
                        __size_: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                Self::ReportBadSeed_tuple_WasmOpcode_Float32_Float32_ref(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<tuple_WasmOpcode_Float32_Float32>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_f186c(
                &raw mut status,
                domains,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                    &raw mut corpus_value,
                ),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed_tuple_WasmOpcode_Float32_Float32_ref(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back_CopyableAny_ref(
                &raw mut (*this).base.seeds_,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::ctor_Registration_93e9_ref(ret, this);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__95503(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>::ctor_RegistrationWithSeedsBase_37f5_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

pub type Registration_e44f = internal_Registration_c20e7<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_array_Simd128_4_85d3,
>;

pub type Registration_8f4b = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_array_Simd128_4_dfa1,
>;

impl rt::Destroy for Registration_8f4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_8f4b) {
        Registration_8f4b::internal_dtor_0e6a7::<
            unsafe fn(*mut TypedDomainConcept<tuple_array_Simd128_4_a123>, BitGenRef) -> tuple_array_Simd128_4_a123,
            unsafe fn(
                *const TypedDomainConcept<tuple_array_Simd128_4_a123>,
                *const CopyableAny,
            ) -> tuple_array_Simd128_4_a123,
        >(this)
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    internal_Registration_a6e4f<Fixture, rt::MemberFn, internal_RegistrationWithDomainsBase_e9ac9<T, U, V, W, X>>
{
    #[inline]
    pub unsafe fn internal_dtor_0e6a7<Y: Copy, Z: Copy>(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        internal_RegistrationWithDomainsBase_e9ac9::<T, U, V, W, X>::dtor::<Y, Z>(
            this as *mut internal_RegistrationWithDomainsBase_e9ac9<T, U, V, W, X>,
        );
    }
}

pub type Registration_45ce = internal_Registration_c20e7<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_WasmOpcode_abb0,
>;

pub type Registration_2465 = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_dd45,
>;

impl rt::Destroy for Registration_2465 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_2465) {
        Registration_2465::internal_dtor_0e6a7::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

pub type Registration_230c = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
>;

impl rt::Destroy for Registration_230c {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_230c) {
        Registration_230c::internal_dtor_78e65::<
            unsafe fn(*mut TypedDomainConcept<tuple_WasmOpcode_7741>, BitGenRef) -> tuple_WasmOpcode_7741,
            unsafe fn(*const TypedDomainConcept<tuple_WasmOpcode_7741>, *const CopyableAny) -> tuple_WasmOpcode_7741,
        >(this)
    }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn ctor_Registration_230c_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_dd45>::ctor(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
            p1 as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn ReportBadSeed_tuple_WasmOpcode_7741_ref(
        this: *mut Self,
        seed: *const tuple_WasmOpcode_7741,
        status: *const Status,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_string_string_string_i32_string(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_692d::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info_.suite_name,
                &raw const (*this).test_info_.test_name,
                &raw const (*this).test_info_.file,
                &raw const (*this).test_info_.line,
                {
                    Status::ToString(t_1.p(), status, status_to_string_mode::kDefault);
                    t_1.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            Registration_230c_ReportBadSeed_Lambda_185 { seed, first: true, _of: std::marker::PhantomData };
        internal_ApplyIndex_4_Lambda_Lambda_54_8afdf(Registration_230c_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_ece5_b9fb4(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_7741>,
    ) {
        let domains = RegistrationWithDomainsBase_WasmOpcode_dd45::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_dd45,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<tuple_WasmOpcode_7741>::FromValue_tuple_WasmOpcode_7741_ref(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const corpus_value,
            ) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Could not turn value into corpus type".as_ptr(),
                        __size_: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                Self::ReportBadSeed_tuple_WasmOpcode_7741_ref(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<tuple_WasmOpcode_7741>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_474c2(
                &raw mut status,
                domains,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                    &raw mut corpus_value,
                ),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed_tuple_WasmOpcode_7741_ref(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back_CopyableAny_ref(
                &raw mut (*this).base.seeds_,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::ctor_Registration_230c_ref(ret, this);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__9c878(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_dd45>::ctor(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    internal_Registration_a6e4f<
        Fixture,
        rt::MemberFn,
        RegistrationWithSeedsBase<internal_RegistrationWithDomainsBase_e9ac9<T, U, V, bool, W>>,
    >
{
    #[inline]
    pub unsafe fn internal_dtor_78e65<X: Copy, Y: Copy>(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase::<internal_RegistrationWithDomainsBase_e9ac9<T, U, V, bool, W>>::internal_dtor_fa775::<
            X,
            Y,
        >(this as *mut RegistrationWithSeedsBase<internal_RegistrationWithDomainsBase_e9ac9<T, U, V, bool, W>>);
    }
}

pub type Registration_c0f4 = internal_Registration_c20e7<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_WasmOpcode_6947,
>;

pub type Registration_2ba0 = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_749c,
>;

impl rt::Destroy for Registration_2ba0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_2ba0) {
        Registration_2ba0::internal_dtor_0e6a7::<
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *mut TypedDomainConcept<tuple_WasmOpcode_ca5a>, BitGenRef),
            unsafe fn(*mut tuple_WasmOpcode_ca5a, *const TypedDomainConcept<tuple_WasmOpcode_ca5a>, *const CopyableAny),
        >(this)
    }
}

pub type Registration_14c9 = internal_Registration_c20e7<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_WasmOpcode_1186,
>;

pub type Registration_3564 = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_4d8f,
>;

impl rt::Destroy for Registration_3564 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_3564) { Registration_3564::internal_dtor_00179(this) }
}

impl Registration_3564 {
    #[inline]
    pub unsafe fn internal_dtor_00179(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_4d8f::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4d8f);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_46758(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_4d8f,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_4d8f::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_4d8f,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

pub type Registration_7916 = internal_Registration_c20e7<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_WasmOpcode_065f,
>;

pub type Registration_b262 = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase_WasmOpcode_4194,
>;

impl rt::Destroy for Registration_b262 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_b262) { Registration_b262::internal_dtor_54819(this) }
}

impl Registration_b262 {
    #[inline]
    pub unsafe fn internal_dtor_54819(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_4194::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4194);
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_29dd_ce632(
        ret: *mut Registration_c06f,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_25df>,
    ) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_4194);
            rt::temp!(t_3, RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>);
            rt::temp!(t_1, Registration_c06f);
            Registration_c06f::internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__4f951(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_4194>::ctor_RegistrationWithDomainsBase_WasmOpcode_4194(t_3.p(), {
                    RegistrationWithDomainsBase_WasmOpcode_4194::ctor(t_4.p(), this as *mut RegistrationWithDomainsBase_WasmOpcode_4194);
                    t_4.live()
                });
                    t_3.live()
                },
            );
            Registration_c06f::internal_WithSeeds_Span_29dd_9e7ee(ret, t_1.live(), seeds);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_a163b(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_4194,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_4194::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

pub type Registration_c06f = internal_Registration_a6e4f<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
>;

impl rt::Destroy for Registration_c06f {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_c06f) { Registration_c06f::internal_dtor_fe3fe(this) }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn ctor_Registration_c06f_ref(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_4194>::ctor_RegistrationWithSeedsBase_6c44_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>, p1 as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn internal_dtor_fe3fe(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_4194>::internal_dtor_85d6a(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
        );
    }

    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_WasmOpcode_25df, status: *const Status) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_string_string_string_i32_string(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_692d::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info_.suite_name,
                &raw const (*this).test_info_.test_name,
                &raw const (*this).test_info_.file,
                &raw const (*this).test_info_.line,
                {
                    Status::ToString(t_1.p(), status, status_to_string_mode::kDefault);
                    t_1.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            Registration_c06f_ReportBadSeed_Lambda_185 { seed, first: true, _of: std::marker::PhantomData };
        internal_ApplyIndex_9_Lambda_Lambda_54_b9740(Registration_c06f_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_29dd_9e7ee(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_25df>,
    ) {
        let domains = RegistrationWithDomainsBase_WasmOpcode_4194::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_4194,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<tuple_WasmOpcode_25df>::FromValue_tuple_WasmOpcode_25df_ref(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const corpus_value,
            ) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Could not turn value into corpus type".as_ptr(),
                        __size_: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<tuple_WasmOpcode_25df>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e1739(
                &raw mut status,
                domains,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                    &raw mut corpus_value,
                ),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back_CopyableAny_ref(
                &raw mut (*this).base.seeds_,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::ctor_Registration_c06f_ref(ret, this);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__4f951(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_4194>::ctor_RegistrationWithSeedsBase_6c44_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

pub type Registration_a3a5 = internal_Registration_c20e7<
    TypeCanonicalizerTest,
    rt::MemberFn,
    internal_DefaultRegistrationBase_47789<vector_Module>,
>;

pub type Registration_53ff = internal_Registration_a6e4f<
    TypeCanonicalizerTest,
    rt::MemberFn,
    internal_RegistrationWithDomainsBase_d3725<vector_Module>,
>;

impl rt::Destroy for Registration_53ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_53ff) {
        Registration_53ff::internal_dtor_8d929::<
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *mut TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                BitGenRef,
            ),
            unsafe fn(
                *mut __Cr_tuple_39ed7<vector_Module>,
                *const TypedDomainConcept<__Cr_tuple_39ed7<vector_Module>>,
                *const CopyableAny,
            ),
        >(this)
    }
}

pub type Registration_040b =
    internal_Registration_c20e7<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBase_i32_i32_vector_u8>;

pub type Registration_78b3 =
    internal_Registration_a6e4f<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase_i32_i32_vector_u8>;

impl rt::Destroy for Registration_78b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_78b3) {
        Registration_78b3::internal_dtor_41b73::<
            unsafe fn(*mut tuple_i32_i32_vector_u8, *mut TypedDomainConcept<tuple_i32_i32_vector_u8>, BitGenRef),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8>,
                *const CopyableAny,
            ),
        >(this)
    }
}

pub type Registration_5795 =
    internal_Registration_c20e7<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBase_i32_i32_vector_u8_bool>;

pub type Registration_338b =
    internal_Registration_a6e4f<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase_i32_i32_vector_u8_bool>;

impl rt::Destroy for Registration_338b {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_338b) {
        Registration_338b::internal_dtor_0e6a7::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(this)
    }
}

pub type Registration_06c6 = internal_Registration_a6e4f<
    ModuleGenerationTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>,
>;

impl rt::Destroy for Registration_06c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_06c6) {
        Registration_06c6::internal_dtor_78e65::<
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *mut TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                BitGenRef,
            ),
            unsafe fn(
                *mut tuple_i32_i32_vector_u8_bool,
                *const TypedDomainConcept<tuple_i32_i32_vector_u8_bool>,
                *const CopyableAny,
            ),
        >(this)
    }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>::ctor_RegistrationWithSeedsBase_3f8a_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>, p1 as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn ReportBadSeed_tuple_i32_i32_vector_u8_bool_ref(
        this: *mut Self,
        seed: *const tuple_i32_i32_vector_u8_bool,
        status: *const Status,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            FPrintF_string_string_string_i32_string(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_692d::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info_.suite_name,
                &raw const (*this).test_info_.test_name,
                &raw const (*this).test_info_.file,
                &raw const (*this).test_info_.line,
                {
                    Status::ToString(t_1.p(), status, status_to_string_mode::kDefault);
                    t_1.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            Registration_06c6_ReportBadSeed_Lambda_185 { seed, first: true, _of: std::marker::PhantomData };
        internal_ApplyIndex_4_Lambda_Lambda_54_026be(Registration_06c6_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn internal_WithSeeds_Span_14a1_bfeaa(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<tuple_i32_i32_vector_u8_bool>,
    ) {
        let domains = RegistrationWithDomainsBase_i32_i32_vector_u8_bool::GetDomains(
            this as *const RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            Domain::<tuple_i32_i32_vector_u8_bool>::FromValue_tuple_i32_i32_vector_u8_bool_ref(
                &raw mut corpus_value,
                domains,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                &raw const corpus_value,
            ) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Could not turn value into corpus type".as_ptr(),
                        __size_: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                Self::ReportBadSeed_tuple_i32_i32_vector_u8_bool_ref(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<tuple_i32_i32_vector_u8_bool>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_0bce2(
                &raw mut status,
                domains,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                    &raw mut corpus_value,
                ),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed_tuple_i32_i32_vector_u8_bool_ref(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back_CopyableAny_ref(
                &raw mut (*this).base.seeds_,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::ctor(ret, this);
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__18c29(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>::ctor_RegistrationWithSeedsBase_3f8a_ref(this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_fcce {
    /// Registers domains for a property function as a `TupleOf` individual
    /// domains. This is useful when the domains are specified indirectly, e.g.,
    /// when they are returned from a helper function. For example:
    ///
    /// auto StringAndIndex(int size) {
    ///   return TupleOf(String().WithSize(size), InRange(0, size - 1));
    /// }
    ///
    /// void MyProperty(std::string s, int i) { ... }
    /// FUZZ_TEST(MySuite, MyProperty).WithDomains(StringAndIndex(10));
    #[inline]
    pub unsafe fn WithDomains_a17a(
        ret: *mut Registration_NoFixture_fn_61b4,
        this: *mut Self,
        domain: *mut AggregateOfImpl_ef16,
    ) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_string_string);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_NoFixture_fn_61b4::ctor_BasicTestInfo_fn_RegistrationWithDomainsBase_st(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_string_string {
                        domains_: Domain::<tuple_string_string>::new_e596(domain as *mut DomainBase_49a0),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    /// Registers a domain for each parameter of the property function. This is the
    /// recommended approach when domains are explicitly listed as part of the fuzz
    /// test definition. For example:
    ///
    /// void MyProperty(std::string s, int n) { ... }
    /// FUZZ_TEST(MySuite, MyProperty).WithDomains(String(), Positive<int>());
    #[inline]
    pub unsafe fn WithDomains_a59a(
        ret: *mut Registration_NoFixture_fn_61b4,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
        domains_2: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    ) {
        {
            rt::temp!(t_2, SequenceContainerOfImpl_string_InRangeImpl_i8);
            rt::temp!(t_3, SequenceContainerOfImpl_string_InRangeImpl_i8);
            rt::temp!(t_1, AggregateOfImpl_ef16);
            TupleOf_16d9(
                t_1.p(),
                {
                    SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(t_2.p(), domains);
                    t_2.live()
                },
                {
                    SequenceContainerOfImpl_string_InRangeImpl_i8::internal_ctor_SequenceContainerOfImpl_string_InRangeImpl_i8_r_ef42e(t_3.p(), domains_2);
                    t_3.live()
                },
            );
            Self::WithDomains_a17a(ret, this, t_1.live());
        }
    }
}

impl Registration_NoFixture_fn_3dd7 {
    #[inline]
    pub unsafe fn WithDomains_7cdd(
        ret: *mut Registration_NoFixture_fn_204e,
        this: *mut Self,
        domain: *mut AggregateOfImpl_85b5,
    ) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_NoFixture_fn_204e::ctor_BasicTestInfo_fn_RegistrationWithDomainsBase_ve(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = internal_RegistrationWithDomainsBase_b6571::<vector_i32, i32, __tuple_impl_55a5> {
                        domains_: Domain::<tuple_vector_i32_i32>::new_ffb7(domain as *mut DomainBase_052d),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_fd05(
        ret: *mut Registration_NoFixture_fn_204e,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
        domains_2: *mut InRangeImpl<i32>,
    ) {
        {
            rt::temp!(t_2, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32);
            rt::temp!(t_3, InRangeImpl<i32>);
            rt::temp!(t_1, AggregateOfImpl_85b5);
            TupleOf_20a3(
                t_1.p(),
                {
                    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__777b6(t_2.p(), domains);
                    t_2.live()
                },
                {
                    InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_3.p(), domains_2);
                    t_3.live()
                },
            );
            Self::WithDomains_7cdd(ret, this, t_1.live());
        }
    }
}

impl Registration_JSONTest_member_0a94 {
    #[inline]
    pub unsafe fn WithDomains_MapImpl_fn_Domain_Value_AggregateOfImpl_tuple_string_0_4be0(
        ret: *mut Registration_JSONTest_member_1aff,
        this: *mut Self,
        domain: *mut AggregateOfImpl_tuple_string_0_4be0,
    ) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_JSONTest_member_1aff::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_8927a(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = internal_RegistrationWithDomainsBase_d3725::<basic_string<i8>> {
                        domains_: Domain_tuple_string::new_095a(domain as *mut DomainBase_0ac7),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_MapImpl_fn_Domain_Value(
        ret: *mut Registration_JSONTest_member_1aff,
        this: *mut Self,
        domains: *mut MapImpl_fn_Domain_Value,
    ) {
        {
            rt::temp!(t_2, MapImpl_fn_Domain_Value);
            rt::temp!(t_1, AggregateOfImpl_tuple_string_0_4be0);
            TupleOf_MapImpl_fn_Domain_Value(t_1.p(), {
                MapImpl_fn_Domain_Value::internal_ctor_MapImpl_fn_Domain_Value_ref_9bf10(t_2.p(), domains);
                t_2.live()
            });
            Self::WithDomains_MapImpl_fn_Domain_Value_AggregateOfImpl_tuple_string_0_4be0(ret, this, t_1.live());
        }
    }
}

impl Registration_bda9 {
    #[inline]
    pub unsafe fn WithDomains_f7c5(ret: *mut Registration_168e, this: *mut Self, domain: *mut AggregateOfImpl_c116) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_168e::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_bc974(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = internal_RegistrationWithDomainsBase_d3725::<ModuleGraphSpec> {
                        domains_: Domain::<__Cr_tuple_39ed7<ModuleGraphSpec>>::new_b4b2(domain as *mut DomainBase_adc5),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_0eb6(
        ret: *mut Registration_168e,
        this: *mut Self,
        domains: *mut AggregateOfImpl_ModuleGraphSpec_b23a,
    ) {
        {
            rt::temp!(t_2, AggregateOfImpl_ModuleGraphSpec_b23a);
            rt::temp!(t_1, AggregateOfImpl_c116);
            TupleOf_5da3(t_1.p(), {
                AggregateOfImpl_ModuleGraphSpec_b23a::internal_ctor_AggregateOfImpl_ModuleGraphSpec_b23a_ref_f7b50(
                    t_2.p(),
                    domains,
                );
                t_2.live()
            });
            Self::WithDomains_f7c5(ret, this, t_1.live());
        }
    }
}

impl Registration_8b3c {
    #[inline]
    pub unsafe fn WithDomains_1b71(ret: *mut Registration_181a, this: *mut Self, domain: *mut AggregateOfImpl_fd18) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_string_Flags_vector_u8);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_181a::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_77928(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_string_Flags_vector_u8 {
                        domains_: Domain::<tuple_string_Flags_vector_u8>::new_56a7(domain as *mut DomainBase_e618),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_0d0b(
        ret: *mut Registration_181a,
        this: *mut Self,
        domains: *mut InGrammarImpl_PatternNode,
        domains_2: *mut Domain<Flags<i32>>,
        domains_3: *mut Domain<vector_JsType>,
    ) {
        {
            rt::temp!(t_4, InGrammarImpl_PatternNode);
            rt::temp!(t_2, Domain<Flags<i32>>);
            rt::temp!(t_3, Domain<vector_JsType>);
            rt::temp!(t_1, AggregateOfImpl_fd18);
            TupleOf_edb5(
                t_1.p(),
                {
                    *t_4.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(domains);
                    t_4.live()
                },
                {
                    Domain::<Flags<i32>>::ctor::<
                        unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
                        unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
                    >(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain::<vector_JsType>::ctor::<
                        unsafe fn(*mut vector_JsType, *mut TypedDomainConcept<vector_JsType>, BitGenRef),
                        unsafe fn(*mut vector_JsType, *const TypedDomainConcept<vector_JsType>, *const CopyableAny),
                    >(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_1b71(ret, this, t_1.live());
        }
    }
}

impl Registration_e905 {
    #[inline]
    pub unsafe fn WithDomains_6ed6(ret: *mut Registration_a721, this: *mut Self, domain: *mut AggregateOfImpl_6a30) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_string_Flags_vector_u16);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_a721::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_d29b9(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_string_Flags_vector_u16 {
                        domains_: Domain::<tuple_string_Flags_vector_u16>::new_42dc(domain as *mut DomainBase_2799),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_d7a7(
        ret: *mut Registration_a721,
        this: *mut Self,
        domains: *mut InGrammarImpl_PatternNode,
        domains_2: *mut Domain<Flags<i32>>,
        domains_3: *mut Domain<vector_u16>,
    ) {
        {
            rt::temp!(t_4, InGrammarImpl_PatternNode);
            rt::temp!(t_2, Domain<Flags<i32>>);
            rt::temp!(t_3, Domain<vector_u16>);
            rt::temp!(t_1, AggregateOfImpl_6a30);
            TupleOf_7fab(
                t_1.p(),
                {
                    *t_4.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(domains);
                    t_4.live()
                },
                {
                    Domain::<Flags<i32>>::ctor::<
                        unsafe fn(*mut TypedDomainConcept<Flags<i32>>, BitGenRef) -> Flags<i32>,
                        unsafe fn(*const TypedDomainConcept<Flags<i32>>, *const CopyableAny) -> Flags<i32>,
                    >(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain::<vector_u16>::ctor::<
                        unsafe fn(*mut vector_u16, *mut TypedDomainConcept<vector_u16>, BitGenRef),
                        unsafe fn(*mut vector_u16, *const TypedDomainConcept<vector_u16>, *const CopyableAny),
                    >(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_6ed6(ret, this, t_1.live());
        }
    }
}

impl Registration_5488 {
    #[inline]
    pub unsafe fn WithDomains_5f29(ret: *mut Registration_a9a6, this: *mut Self, domain: *mut AggregateOfImpl_0700) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_set_i32_set_i32);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_a9a6::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_e062c(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_set_i32_set_i32 {
                        domains_: Domain::<tuple_set_i32_set_i32>::new_cd39(domain as *mut DomainBase_04c2),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_6c8c(
        ret: *mut Registration_a9a6,
        this: *mut Self,
        domains: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        domains_2: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ) {
        {
            rt::temp!(t_2, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
            rt::temp!(t_3, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
            rt::temp!(t_1, AggregateOfImpl_0700);
            TupleOf_eacd(
                t_1.p(),
                {
                    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(t_2.p(), domains);
                    t_2.live()
                },
                {
                    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32::internal_ctor_AssociativeContainerOfImpl_set_i32_InRangeImpl__110f8(t_3.p(), domains_2);
                    t_3.live()
                },
            );
            Self::WithDomains_5f29(ret, this, t_1.live());
        }
    }
}

impl Registration_ec22 {
    #[inline]
    pub unsafe fn WithDomains_InRangeImpl_i32_AggregateOfImpl_tuple_i32_0_InRangeImpl_i32(
        ret: *mut Registration_f95d,
        this: *mut Self,
        domain: *mut AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    ) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, internal_RegistrationWithDomainsBase_d3725<i32>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_f95d::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_b6b8e(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = internal_RegistrationWithDomainsBase_d3725::<i32> {
                        domains_: Domain::<__Cr_tuple_39ed7<i32>>::new_29c5(domain as *mut DomainBase_7ff8),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_InRangeImpl_i32(
        ret: *mut Registration_f95d,
        this: *mut Self,
        domains: *mut InRangeImpl<i32>,
    ) {
        {
            rt::temp!(t_2, InRangeImpl<i32>);
            rt::temp!(t_1, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32);
            TupleOf_InRangeImpl_i32(t_1.p(), {
                InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), domains);
                t_2.live()
            });
            Self::WithDomains_InRangeImpl_i32_AggregateOfImpl_tuple_i32_0_InRangeImpl_i32(ret, this, t_1.live());
        }
    }
}

impl Registration_b0f0 {
    #[inline]
    pub unsafe fn WithDomains_b9a2(ret: *mut Registration_97c5, this: *mut Self, domain: *mut AggregateOfImpl_501d) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_Float32);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_97c5::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_8cf04(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_Float32 {
                        domains_: Domain::<tuple_WasmOpcode_Float32>::new_bf92(domain as *mut DomainBase_10e0),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_5852(
        ret: *mut Registration_97c5,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut Domain<Float32>,
    ) {
        {
            rt::temp!(t_3, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain<Float32>);
            rt::temp!(t_1, AggregateOfImpl_501d);
            TupleOf_c1b0(
                t_1.p(),
                {
                    *t_3.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_3.live()
                },
                {
                    Domain::<Float32>::ctor_Domain_Float32_ref(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::WithDomains_b9a2(ret, this, t_1.live());
        }
    }
}

impl Registration_be76 {
    #[inline]
    pub unsafe fn WithDomains_2578(ret: *mut Registration_3a70, this: *mut Self, domain: *mut AggregateOfImpl_fdc7) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_3a70::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_f5994(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
                        domains_: Domain::<tuple_WasmOpcode_Float32_Float32>::new_b791(domain as *mut DomainBase_4868),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_d8da(
        ret: *mut Registration_3a70,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut Domain<Float32>,
        domains_3: *mut Domain<Float32>,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain<Float32>);
            rt::temp!(t_3, Domain<Float32>);
            rt::temp!(t_1, AggregateOfImpl_fdc7);
            TupleOf_adfa(
                t_1.p(),
                {
                    *t_4.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_4.live()
                },
                {
                    Domain::<Float32>::ctor_Domain_Float32_ref(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain::<Float32>::ctor_Domain_Float32_ref(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_2578(ret, this, t_1.live());
        }
    }
}

impl Registration_e44f {
    #[inline]
    pub unsafe fn WithDomains_676e(ret: *mut Registration_8f4b, this: *mut Self, domain: *mut AggregateOfImpl_0eec) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_array_Simd128_4_dfa1);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_8f4b::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_b41e2(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
                        domains_: Domain::<tuple_array_Simd128_4_a123>::new_2671(domain as *mut DomainBase_29c2),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_623b(
        ret: *mut Registration_8f4b,
        this: *mut Self,
        domains: *mut AggregateOfImpl_array_Simd128_4_f915,
        domains_2: *mut Domain<FuzzExtMulPairwiseTree>,
        domains_3: *mut InRangeImpl<i32>,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_2, AggregateOfImpl_array_Simd128_4_f915);
            rt::temp!(t_3, Domain<FuzzExtMulPairwiseTree>);
            rt::temp!(t_4, InRangeImpl<i32>);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::temp!(t_1, AggregateOfImpl_0eec);
            TupleOf_6a69(
                t_1.p(),
                {
                    AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
                        t_2.p(),
                        domains,
                    );
                    t_2.live()
                },
                {
                    Domain::<FuzzExtMulPairwiseTree>::ctor::<
                        unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree,
                        unsafe fn(
                            *const TypedDomainConcept<FuzzExtMulPairwiseTree>,
                            *const CopyableAny,
                        ) -> FuzzExtMulPairwiseTree,
                    >(t_3.p(), domains_2);
                    t_3.live()
                },
                {
                    InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_4.p(), domains_3);
                    t_4.live()
                },
                {
                    *t_5.p() = ArbitraryImpl_bool::new(domains_4);
                    t_5.live()
                },
            );
            Self::WithDomains_676e(ret, this, t_1.live());
        }
    }
}

impl Registration_45ce {
    #[inline]
    pub unsafe fn WithDomains_167e(ret: *mut Registration_2465, this: *mut Self, domain: *mut AggregateOfImpl_a0e1) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_dd45);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_2465::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_c1ace(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_dd45 {
                        domains_: Domain::<tuple_WasmOpcode_7741>::new_d2a5(domain as *mut DomainBase_f3e1),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_db32(
        ret: *mut Registration_2465,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut AggregateOfImpl_array_Simd128_3_fe02,
        domains_3: *mut InRangeImpl<i32>,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, AggregateOfImpl_array_Simd128_3_fe02);
            rt::temp!(t_3, InRangeImpl<i32>);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::temp!(t_1, AggregateOfImpl_a0e1);
            TupleOf_793c(
                t_1.p(),
                {
                    *t_4.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_4.live()
                },
                {
                    AggregateOfImpl_array_Simd128_3_fe02::internal_ctor_AggregateOfImpl_array_Simd128_3_fe02_ref_40604(
                        t_2.p(),
                        domains_2,
                    );
                    t_2.live()
                },
                {
                    InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_3.p(), domains_3);
                    t_3.live()
                },
                {
                    *t_5.p() = ArbitraryImpl_bool::new(domains_4);
                    t_5.live()
                },
            );
            Self::WithDomains_167e(ret, this, t_1.live());
        }
    }
}

impl Registration_c0f4 {
    #[inline]
    pub unsafe fn WithDomains_0e16(ret: *mut Registration_2ba0, this: *mut Self, domain: *mut AggregateOfImpl_860a) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_749c);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_2ba0::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_196ed(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_749c {
                        domains_: Domain::<tuple_WasmOpcode_ca5a>::new_bff4(domain as *mut DomainBase_af1a),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_ac4c(
        ret: *mut Registration_2ba0,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut ElementOfImpl_WasmOpcode,
        domains_3: *mut Domain<Simd128>,
        domains_4: *mut FilterImpl<vector_FuzzBinopOp>,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::temp!(t_5, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, FilterImpl<vector_FuzzBinopOp>);
            rt::temp!(t_1, AggregateOfImpl_860a);
            TupleOf_6ddc(
                t_1.p(),
                {
                    *t_4.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_4.live()
                },
                {
                    *t_5.p() = ElementOfImpl_WasmOpcode::new(domains_2);
                    t_5.live()
                },
                {
                    Domain::<Simd128>::ctor_Domain_Simd128_ref(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    FilterImpl::<vector_FuzzBinopOp>::internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_e573e(
                        t_3.p(),
                        domains_4,
                    );
                    t_3.live()
                },
            );
            Self::WithDomains_0e16(ret, this, t_1.live());
        }
    }
}

impl Registration_14c9 {
    #[inline]
    pub unsafe fn WithDomains_961c(ret: *mut Registration_3564, this: *mut Self, domain: *mut AggregateOfImpl_aa58) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_4d8f);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_3564::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_46758(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_4d8f {
                        domains_: Domain::<tuple_WasmOpcode_913c>::new_f1f8(domain as *mut DomainBase_b87e),
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_2ace(
        ret: *mut Registration_3564,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut ElementOfImpl_WasmOpcode,
        domains_3: *mut ElementOfImpl_WasmOpcode,
        domains_4: *mut AggregateOfImpl_array_Simd128_4_f915,
        domains_5: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_6: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_7: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_8: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_9: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_10: *mut AggregateOfImpl_array_u8_16_0_89f1,
        domains_11: *mut InRangeImpl<i32>,
        domains_12: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_10, ElementOfImpl_WasmOpcode);
            rt::temp!(t_11, ElementOfImpl_WasmOpcode);
            rt::temp!(t_12, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, AggregateOfImpl_array_Simd128_4_f915);
            rt::temp!(t_3, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_4, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_5, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_6, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_7, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_8, AggregateOfImpl_array_u8_16_0_89f1);
            rt::temp!(t_9, InRangeImpl<i32>);
            rt::temp!(t_13, ArbitraryImpl_bool);
            rt::temp!(t_1, AggregateOfImpl_aa58);
            TupleOf_5171(
                t_1.p(),
                {
                    *t_10.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_10.live()
                },
                {
                    *t_11.p() = ElementOfImpl_WasmOpcode::new(domains_2);
                    t_11.live()
                },
                {
                    *t_12.p() = ElementOfImpl_WasmOpcode::new(domains_3);
                    t_12.live()
                },
                {
                    AggregateOfImpl_array_Simd128_4_f915::internal_ctor_AggregateOfImpl_array_Simd128_4_f915_ref_dc144(
                        t_2.p(),
                        domains_4,
                    );
                    t_2.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_3.p(),
                        domains_5,
                    );
                    t_3.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_4.p(),
                        domains_6,
                    );
                    t_4.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_5.p(),
                        domains_7,
                    );
                    t_5.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_6.p(),
                        domains_8,
                    );
                    t_6.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_7.p(),
                        domains_9,
                    );
                    t_7.live()
                },
                {
                    AggregateOfImpl_array_u8_16_0_89f1::internal_ctor_AggregateOfImpl_array_u8_16_0_89f1_ref_ff305(
                        t_8.p(),
                        domains_10,
                    );
                    t_8.live()
                },
                {
                    InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_9.p(), domains_11);
                    t_9.live()
                },
                {
                    *t_13.p() = ArbitraryImpl_bool::new(domains_12);
                    t_13.live()
                },
            );
            Self::WithDomains_961c(ret, this, t_1.live());
        }
    }
}

impl Registration_7916 {
    #[inline]
    pub unsafe fn WithDomains_7742(ret: *mut Registration_b262, this: *mut Self, domain: *mut AggregateOfImpl_0be6) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_WasmOpcode_4194);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_b262::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_a163b(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_4194 {
                        domains_: Domain::<tuple_WasmOpcode_25df>::new_25a6(domain as *mut DomainBase_d879),
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_6a81(
        ret: *mut Registration_b262,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut ElementOfImpl_WasmOpcode,
        domains_3: *mut ElementOfImpl_WasmOpcode,
        domains_4: *mut ElementOfImpl_WasmOpcode,
        domains_5: *mut AggregateOfImpl_array_Simd128_2_fa4c,
        domains_6: *mut OneOfImpl_2538,
        domains_7: *mut InRangeImpl<u8>,
        domains_8: *mut InRangeImpl<i32>,
        domains_9: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_6, ElementOfImpl_WasmOpcode);
            rt::temp!(t_7, ElementOfImpl_WasmOpcode);
            rt::temp!(t_8, ElementOfImpl_WasmOpcode);
            rt::temp!(t_9, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, AggregateOfImpl_array_Simd128_2_fa4c);
            rt::temp!(t_3, OneOfImpl_2538);
            rt::temp!(t_4, InRangeImpl<u8>);
            rt::temp!(t_5, InRangeImpl<i32>);
            rt::temp!(t_10, ArbitraryImpl_bool);
            rt::temp!(t_1, AggregateOfImpl_0be6);
            TupleOf_dc8a(
                t_1.p(),
                {
                    *t_6.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_6.live()
                },
                {
                    *t_7.p() = ElementOfImpl_WasmOpcode::new(domains_2);
                    t_7.live()
                },
                {
                    *t_8.p() = ElementOfImpl_WasmOpcode::new(domains_3);
                    t_8.live()
                },
                {
                    *t_9.p() = ElementOfImpl_WasmOpcode::new(domains_4);
                    t_9.live()
                },
                {
                    AggregateOfImpl_array_Simd128_2_fa4c::internal_ctor_AggregateOfImpl_array_Simd128_2_fa4c_ref_52b9f(
                        t_2.p(),
                        domains_5,
                    );
                    t_2.live()
                },
                {
                    OneOfImpl_2538::internal_ctor_OneOfImpl_2538_ref_a9894(t_3.p(), domains_6);
                    t_3.live()
                },
                {
                    InRangeImpl::<u8>::internal_ctor_InRangeImpl_u8_ref_1af5f(t_4.p(), domains_7);
                    t_4.live()
                },
                {
                    InRangeImpl::<i32>::internal_ctor_InRangeImpl_i32_ref_7193b(t_5.p(), domains_8);
                    t_5.live()
                },
                {
                    *t_10.p() = ArbitraryImpl_bool::new(domains_9);
                    t_10.live()
                },
            );
            Self::WithDomains_7742(ret, this, t_1.live());
        }
    }
}

impl Registration_a3a5 {
    #[inline]
    pub unsafe fn WithDomains_0da8(ret: *mut Registration_53ff, this: *mut Self, domain: *mut AggregateOfImpl_0512) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, internal_RegistrationWithDomainsBase_d3725<vector_Module>);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_53ff::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_e3da8(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = internal_RegistrationWithDomainsBase_d3725::<vector_Module> {
                        domains_: Domain::<__Cr_tuple_39ed7<vector_Module>>::new_e3bf(domain as *mut DomainBase_58c0),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_6e39(
        ret: *mut Registration_53ff,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
    ) {
        {
            rt::temp!(t_2, SequenceContainerOfImpl_vector_Module_Domain_Module);
            rt::temp!(t_1, AggregateOfImpl_0512);
            TupleOf_691a(t_1.p(), {
                SequenceContainerOfImpl_vector_Module_Domain_Module::internal_ctor_SequenceContainerOfImpl_vector_Module_Domain_Mo_7a06f(t_2.p(), domains);
                t_2.live()
            });
            Self::WithDomains_0da8(ret, this, t_1.live());
        }
    }
}

impl Registration_040b {
    #[inline]
    pub unsafe fn WithDomains_129b(ret: *mut Registration_78b3, this: *mut Self, domain: *mut AggregateOfImpl_daa3) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_i32_i32_vector_u8);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_78b3::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_d5a52(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_i32_i32_vector_u8 {
                        domains_: Domain::<tuple_i32_i32_vector_u8>::new_ffe3(domain as *mut DomainBase_2360),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_240a(
        ret: *mut Registration_78b3,
        this: *mut Self,
        domains: *mut ArbitraryImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ) {
        {
            rt::temp!(t_3, ArbitraryImpl<i32>);
            rt::temp!(t_4, ArbitraryImpl<i32>);
            rt::temp!(t_2, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
            rt::temp!(t_1, AggregateOfImpl_daa3);
            TupleOf_fba5(
                t_1.p(),
                {
                    *t_3.p() = ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(domains);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(domains_2);
                    t_4.live()
                },
                {
                    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(t_2.p(), domains_3);
                    t_2.live()
                },
            );
            Self::WithDomains_129b(ret, this, t_1.live());
        }
    }
}

impl Registration_5795 {
    #[inline]
    pub unsafe fn WithDomains_f55d(ret: *mut Registration_338b, this: *mut Self, domain: *mut AggregateOfImpl_a415) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_i32_i32_vector_u8_bool);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_338b::internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_ec1a3(
                ret,
                t_1.live(),
                (*this).target_function_,
                {
                    *t_2.p() = RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
                        domains_: Domain::<tuple_i32_i32_vector_u8_bool>::new_b7cd(domain as *mut DomainBase_dc40),
                        _of: std::marker::PhantomData,
                    };
                    t_2.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn WithDomains_0ea5(
        ret: *mut Registration_338b,
        this: *mut Self,
        domains: *mut ArbitraryImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_3, ArbitraryImpl<i32>);
            rt::temp!(t_4, ArbitraryImpl<i32>);
            rt::temp!(t_2, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::temp!(t_1, AggregateOfImpl_a415);
            TupleOf_64ad(
                t_1.p(),
                {
                    *t_3.p() = ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(domains);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImpl::<i32>::new_ArbitraryImpl_i32_ref(domains_2);
                    t_4.live()
                },
                {
                    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8::internal_ctor_SequenceContainerOfImpl_vector_u8_ArbitraryImpl_2bbb5(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    *t_5.p() = ArbitraryImpl_bool::new(domains_4);
                    t_5.live()
                },
            );
            Self::WithDomains_f55d(ret, this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_ReportBadSeed_Lambda_185<Fixture, Base, T> {
    pub seed: *const T,
    pub first: bool,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

pub type Registration_c06f_ReportBadSeed_Lambda_185 = Registration_ReportBadSeed_Lambda_185<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
    tuple_WasmOpcode_25df,
>;

pub type Registration_06c6_ReportBadSeed_Lambda_185 = Registration_ReportBadSeed_Lambda_185<
    ModuleGenerationTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>,
    tuple_i32_i32_vector_u8_bool,
>;

pub type Registration_93e9_ReportBadSeed_Lambda_185 = Registration_ReportBadSeed_Lambda_185<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
    tuple_WasmOpcode_Float32_Float32,
>;

pub type Registration_230c_ReportBadSeed_Lambda_185 = Registration_ReportBadSeed_Lambda_185<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
    tuple_WasmOpcode_7741,
>;

pub type Registration_236f_ReportBadSeed_Lambda_185 = Registration_ReportBadSeed_Lambda_185<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
    tuple_WasmOpcode_Float32,
>;

impl Registration_236f_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_185_169b3(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_185_c3f67(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_WasmOpcode_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_93e9_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_185_23c50(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_185_0bc64(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_1_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_185_8568a(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut internal_AutodetectTypePrinter_658_23bff(),
            get_2_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_230c_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_185_76514(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_2125((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_185_76f24(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_3(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_1_WasmOpcode_e792((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_185_09ef4(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_1d74((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_185_18d48(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_WasmOpcode_65ee((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_c06f_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_185_553f3(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_WasmOpcode_5943((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_185_c6b5c(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_WasmOpcode_d378((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_185_02b0c(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_2_WasmOpcode_5758((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_185_382f5(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_WasmOpcode_41f5((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *mut Self, I: integral_constant<usize>) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_2(
            &mut internal_AutodetectTypePrinter_658_c09b9(),
            get_4_WasmOpcode_801e((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *mut Self, I: integral_constant<usize>) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_5_WasmOpcode_60be((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *mut Self, I: integral_constant<usize>) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_u8(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_6_WasmOpcode_5668((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *mut Self, I: integral_constant<usize>) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_7_WasmOpcode_2695((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *mut Self, I: integral_constant<usize>) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_8_WasmOpcode_1fe7((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_06c6_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_185_603b3(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_0_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_185_2171e(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_1_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_185_78d5c(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        internal_AutodetectTypePrinter_658_ad147().PrintUserValue_vector_u8(
            get_2_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_185_1f1cc(
        this: *mut Self,
        I: integral_constant<usize>,
    ) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &internal_AutodetectTypePrinter_658_46841(),
            *get_3_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_ReportBadSeed_Lambda_193<Fixture, Base, T> {
    pub print_one_arg: *mut Registration_ReportBadSeed_Lambda_185<Fixture, Base, T>,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

pub type Registration_c06f_ReportBadSeed_Lambda_193 = Registration_ReportBadSeed_Lambda_193<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_4194>,
    tuple_WasmOpcode_25df,
>;

pub type Registration_230c_ReportBadSeed_Lambda_193 = Registration_ReportBadSeed_Lambda_193<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>,
    tuple_WasmOpcode_7741,
>;

pub type Registration_236f_ReportBadSeed_Lambda_193 = Registration_ReportBadSeed_Lambda_193<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>,
    tuple_WasmOpcode_Float32,
>;

pub type Registration_93e9_ReportBadSeed_Lambda_193 = Registration_ReportBadSeed_Lambda_193<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>,
    tuple_WasmOpcode_Float32_Float32,
>;

pub type Registration_06c6_ReportBadSeed_Lambda_193 = Registration_ReportBadSeed_Lambda_193<
    ModuleGenerationTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>,
    tuple_i32_i32_vector_u8_bool,
>;

impl Registration_236f_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_c4bb(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        Registration_236f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_0_integral_constant_usize_0_185_169b3((*this).print_one_arg, I);
        Registration_236f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_1_integral_constant_usize_1_185_c3f67((*this).print_one_arg, I_2);
    }
}

impl Registration_93e9_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_1b37(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        Registration_93e9_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_0_integral_constant_usize_0_185_23c50((*this).print_one_arg, I);
        Registration_93e9_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_1_integral_constant_usize_1_185_0bc64((*this).print_one_arg, I_2);
        Registration_93e9_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_2_integral_constant_usize_2_185_8568a((*this).print_one_arg, I_3);
    }
}

impl Registration_230c_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_a0d9(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        Registration_230c_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_0_integral_constant_usize_0_185_76514((*this).print_one_arg, I);
        Registration_230c_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_1_integral_constant_usize_1_185_76f24((*this).print_one_arg, I_2);
        Registration_230c_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_2_integral_constant_usize_2_185_09ef4((*this).print_one_arg, I_3);
        Registration_230c_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_3_integral_constant_usize_3_185_18d48((*this).print_one_arg, I_4);
    }
}

impl Registration_c06f_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_7975(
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
    ) {
        Registration_c06f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_0_integral_constant_usize_0_185_553f3((*this).print_one_arg, I);
        Registration_c06f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_1_integral_constant_usize_1_185_c6b5c((*this).print_one_arg, I_2);
        Registration_c06f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_2_integral_constant_usize_2_185_02b0c((*this).print_one_arg, I_3);
        Registration_c06f_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_3_integral_constant_usize_3_185_382f5((*this).print_one_arg, I_4);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_4((*this).print_one_arg, I_5);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_5((*this).print_one_arg, I_6);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_6((*this).print_one_arg, I_7);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_7((*this).print_one_arg, I_8);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_8((*this).print_one_arg, I_9);
    }
}

impl Registration_06c6_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_0e2c(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        Registration_06c6_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_0_integral_constant_usize_0_185_603b3((*this).print_one_arg, I);
        Registration_06c6_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_1_integral_constant_usize_1_185_2171e((*this).print_one_arg, I_2);
        Registration_06c6_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_2_integral_constant_usize_2_185_78d5c((*this).print_one_arg, I_3);
        Registration_06c6_ReportBadSeed_Lambda_185::internal_call_integral_constant_usize_3_integral_constant_usize_3_185_1f1cc((*this).print_one_arg, I_4);
    }
}

impl Registration_97c5 {
    #[inline]
    pub unsafe fn internal_WithSeeds_Span_const_tuple_WasmOpcode_Float32_9e072(
        ret: *mut Registration_236f,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_Float32>,
    ) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_Float32);
            rt::temp!(t_3, RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32>);
            rt::temp!(t_1, Registration_236f);
            Registration_236f::internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__f1862(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32>::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32(t_3.p(), {
                    RegistrationWithDomainsBase_WasmOpcode_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_ref(t_4.p(), this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32);
                    t_4.live()
                });
                    t_3.live()
                },
            );
            Registration_236f::internal_WithSeeds_Span_const_tuple_WasmOpcode_Float32_1a378(ret, t_1.live(), seeds);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_8cf04(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_3a70 {
    #[inline]
    pub unsafe fn internal_WithSeeds_Span_53df_1714e(
        ret: *mut Registration_93e9,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_Float32_Float32>,
    ) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
            rt::temp!(t_3, RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>);
            rt::temp!(t_1, Registration_93e9);
            Registration_93e9::internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__95503(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_Float32_Float32>::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32(t_3.p(), {
                    RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32_ref(t_4.p(), this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
                    t_4.live()
                });
                    t_3.live()
                },
            );
            Registration_93e9::internal_WithSeeds_Span_53df_68a67(ret, t_1.live(), seeds);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_f5994(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32_ref(this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_2465 {
    #[inline]
    pub unsafe fn internal_WithSeeds_Span_ece5_4ee11(
        ret: *mut Registration_230c,
        this: *mut Self,
        seeds: Span<tuple_WasmOpcode_7741>,
    ) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_dd45);
            rt::temp!(t_3, RegistrationWithSeedsBase<RegistrationWithDomainsBase_WasmOpcode_dd45>);
            rt::temp!(t_1, Registration_230c);
            Registration_230c::internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__9c878(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase_WasmOpcode_dd45>::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45(t_3.p(), {
                    RegistrationWithDomainsBase_WasmOpcode_dd45::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45_ref(t_4.p(), this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45);
                    t_4.live()
                });
                    t_3.live()
                },
            );
            Registration_230c::internal_WithSeeds_Span_ece5_b9fb4(ret, t_1.live(), seeds);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_c1ace(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45_ref(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_338b {
    #[inline]
    pub unsafe fn internal_WithSeeds_Span_14a1_e670b(
        ret: *mut Registration_06c6,
        this: *mut Self,
        seeds: Span<tuple_i32_i32_vector_u8_bool>,
    ) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_i32_i32_vector_u8_bool);
            rt::temp!(t_3, RegistrationWithSeedsBase<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>);
            rt::temp!(t_1, Registration_06c6);
            Registration_06c6::internal_ctor_BasicTestInfo_member_RegistrationWithSeedsBase__18c29(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase_i32_i32_vector_u8_bool>::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool(t_3.p(), {
                    RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool_ref(t_4.p(), this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool);
                    t_4.live()
                });
                    t_3.live()
                },
            );
            Registration_06c6::internal_WithSeeds_Span_14a1_bfeaa(ret, t_1.live(), seeds);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_ec1a3(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    ) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool_ref(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> internal_Registration_a6e4f<Fixture, TargetFunction, Base> {
    #[inline]
    pub unsafe fn internal_seeds_const_dc57b(ret: *mut vector_CopyableAny, this: *const Self) {
        *ret = vector_CopyableAny::new();
    }

    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_NoFixture_fn_d06d {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }

    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl<Fixture: Copy, T: Copy> internal_Registration_a6e4f<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>> {
    #[inline]
    pub unsafe fn internal_seeds_const_45961(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor_vector_CopyableAny_ref(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_NoFixture_fn_61b4 {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo_fn_RegistrationWithDomainsBase_st(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
        base: *mut RegistrationWithDomainsBase_string_string,
    ) {
        RegistrationWithDomainsBase_string_string::ctor(this as *mut RegistrationWithDomainsBase_string_string, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_204e {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo_fn_RegistrationWithDomainsBase_ve(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*mut vector_i32, i32)>,
        base: *mut internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>,
    ) {
        <internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>>::ctor_RegistrationWithDomainsBase_vector_i32_i32_ref(this as *mut internal_RegistrationWithDomainsBase_b6571<vector_i32, i32>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_JSONTest_member_1aff {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_8927a(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>,
    ) {
        internal_RegistrationWithDomainsBase_d3725::<basic_string<i8>>::ctor_RegistrationWithDomainsBase_string_ref(
            this as *mut internal_RegistrationWithDomainsBase_d3725<basic_string<i8>>,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_168e {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_bc974(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>,
    ) {
        internal_RegistrationWithDomainsBase_d3725::<ModuleGraphSpec>::ctor_RegistrationWithDomainsBase_ModuleGraphSpec_ref(this as *mut internal_RegistrationWithDomainsBase_d3725<ModuleGraphSpec>, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_181a {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_77928(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_string_Flags_vector_u8,
    ) {
        RegistrationWithDomainsBase_string_Flags_vector_u8::ctor_RegistrationWithDomainsBase_string_Flags_vector_u8_ref(
            this as *mut RegistrationWithDomainsBase_string_Flags_vector_u8,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_a721 {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_d29b9(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_string_Flags_vector_u16,
    ) {
        RegistrationWithDomainsBase_string_Flags_vector_u16::ctor_RegistrationWithDomainsBase_string_Flags_vector_u16_ref(this as *mut RegistrationWithDomainsBase_string_Flags_vector_u16, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_a9a6 {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_e062c(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_set_i32_set_i32,
    ) {
        RegistrationWithDomainsBase_set_i32_set_i32::ctor_RegistrationWithDomainsBase_set_i32_set_i32_ref(
            this as *mut RegistrationWithDomainsBase_set_i32_set_i32,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_f95d {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_b6b8e(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut internal_RegistrationWithDomainsBase_d3725<i32>,
    ) {
        internal_RegistrationWithDomainsBase_d3725::<i32>::ctor(
            this as *mut internal_RegistrationWithDomainsBase_d3725<i32>,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_8f4b {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_b41e2(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1,
    ) {
        RegistrationWithDomainsBase_array_Simd128_4_dfa1::ctor_RegistrationWithDomainsBase_array_Simd128_4_dfa1_ref(
            this as *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_2ba0 {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_196ed(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_749c,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_749c::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_749c,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_53ff {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_e3da8(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut internal_RegistrationWithDomainsBase_d3725<vector_Module>,
    ) {
        internal_RegistrationWithDomainsBase_d3725::<vector_Module>::ctor_RegistrationWithDomainsBase_vector_Module_ref(
            this as *mut internal_RegistrationWithDomainsBase_d3725<vector_Module>,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_78b3 {
    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_member_RegistrationWithDomainsBas_d5a52(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_i32_i32_vector_u8,
    ) {
        RegistrationWithDomainsBase_i32_i32_vector_u8::ctor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

/// Returns a registration for a fuzz test based on `Fixture` and
/// `target_function`. `target_function` must be a pointer to a member function
/// of `Fixture` or its base class.
///
/// This is an advanced API; in almost all cases you should prefer registring
/// your fixture-based fuzz tests with the FUZZ_TEST_F macro. Unlike the macro,
/// this function allows customizing `suite_name`, `test_name`, `file`, and
/// `line`. For example, it is suitable when you want to register fuzz tests with
/// dynamically generated test names.
///
/// Note: If `Fixture` is a GoogleTest fixture, make sure that all fuzz tests
/// registered with `suite_name` also use `Fixture`. Otherwise, you may encounter
/// undefined behavior when it comes to test suite setup and teardown.
pub unsafe fn GetRegistrationWithFixture<Fixture: Copy, T: Copy>(
    ret: *mut internal_Registration_c20e7<Fixture, rt::MemberFn, T>,
    suite_name: *mut basic_string<i8>,
    test_name: *mut basic_string<i8>,
    file: *mut basic_string<i8>,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        internal_Registration_c20e7::<Fixture, rt::MemberFn, T>::ctor(ret, t_1.live(), target_function);
    }
}

/// Returns a registration for a fuzz test based on `target_function`, which
/// should be a function pointer.
///
/// This is an advanced API; in almost all cases you should prefer registring
/// your fuzz tests with the FUZZ_TEST macro. Unlike the macro, this function
/// allows customizing `suite_name`, `test_name`, `file`, and `line`. For
/// example, it is suitable when you want to register fuzz tests with dynamically
/// generated test names.
pub unsafe fn GetRegistration<T: Copy, U: Copy>(
    ret: *mut internal_Registration_c20e7<NoFixture, Option<T>, U>,
    suite_name: *mut basic_string<i8>,
    test_name: *mut basic_string<i8>,
    file: *mut basic_string<i8>,
    line: i32,
    target_function: Option<T>,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = false;
        internal_Registration_c20e7::<NoFixture, Option<T>, U>::ctor(ret, t_1.live(), target_function);
    }
}
