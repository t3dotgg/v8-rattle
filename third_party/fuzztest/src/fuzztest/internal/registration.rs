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

use crate::imports::{cerr, stderr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::unittests::copies::lib::__optional::optional::optional_CopyableAny;
use crate::test_::unittests::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_5, integral_constant_usize_6, integral_constant_usize_7, integral_constant_usize_8,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_CopyableAny;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_524292_524292_692d,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF, FPrintF_string_string_string_i32_string,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::{
    Span_14a1, Span_29dd, Span_53df, Span_const_tuple_WasmOpcode_Float32, Span_ece5,
};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_WasmOpcode_2125, get_0_WasmOpcode_5943, get_0_WasmOpcode_Float32_1094, get_0_WasmOpcode_Float32_Float32_1094,
    get_0_i32_i32_vector_u8_bool_1094, get_1_WasmOpcode_Float32_1094, get_1_WasmOpcode_Float32_Float32_1094,
    get_1_WasmOpcode_d378, get_1_WasmOpcode_e792, get_1_i32_i32_vector_u8_bool_1094, get_2_WasmOpcode_1d74,
    get_2_WasmOpcode_5758, get_2_WasmOpcode_Float32_Float32_1094, get_2_i32_i32_vector_u8_bool_1094,
    get_3_WasmOpcode_41f5, get_3_WasmOpcode_65ee, get_3_i32_i32_vector_u8_bool_1094, get_4_WasmOpcode_801e,
    get_5_WasmOpcode_60be, get_6_WasmOpcode_5668, get_7_WasmOpcode_2695, get_8_WasmOpcode_1fe7, tuple_WasmOpcode_25df,
    tuple_WasmOpcode_7741, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32, tuple_i32_i32_vector_u8_bool,
};
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, Status, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_string, TupleOf_16d9, TupleOf_20a3, TupleOf_5171, TupleOf_5da3, TupleOf_64ad, TupleOf_691a, TupleOf_6a69,
    TupleOf_6ddc, TupleOf_793c, TupleOf_7fab, TupleOf_ArbitraryImpl_string, TupleOf_InRangeImpl_i32,
    TupleOf_MapImpl_fn_Domain_Value, TupleOf_adfa, TupleOf_c1b0, TupleOf_dc8a, TupleOf_eacd, TupleOf_edb5,
    TupleOf_fba5,
};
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
    ArbitraryImpl_bool, ArbitraryImpl_i32, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, SequenceContainerOfImpl_string_InRangeImpl_i8,
    SequenceContainerOfImpl_vector_Module_Domain_Module, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_38bd, Domain_5b9d, Domain_7d8e, Domain_Flags, Domain_Float32, Domain_FuzzExtMulPairwiseTree, Domain_Simd128,
    Domain_e303, Domain_e5c6, Domain_tuple_ModuleGraphSpec, Domain_tuple_WasmOpcode_Float32,
    Domain_tuple_WasmOpcode_Float32_Float32, Domain_tuple_i32, Domain_tuple_i32_i32_vector_u8,
    Domain_tuple_i32_i32_vector_u8_bool, Domain_tuple_set_i32_set_i32, Domain_tuple_string,
    Domain_tuple_string_Flags_vector_u16, Domain_tuple_string_Flags_vector_u8, Domain_tuple_string_string,
    Domain_tuple_vector_Module, Domain_tuple_vector_i32_i32, Domain_vector_u16, Domain_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_04c2, DomainBase_052d, DomainBase_0ac7, DomainBase_10e0, DomainBase_2360, DomainBase_2799,
    DomainBase_29c2, DomainBase_4868, DomainBase_49a0, DomainBase_58c0, DomainBase_7be0, DomainBase_7ff8,
    DomainBase_adc5, DomainBase_af1a, DomainBase_b87e, DomainBase_d879, DomainBase_dc40, DomainBase_e618,
    DomainBase_f3e1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_WasmOpcode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl_vector_FuzzBinopOp;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::InGrammarImpl_PatternNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{InRangeImpl_i32, InRangeImpl_u8};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImpl_fn_Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl_2538;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_2_Lambda_Lambda_54_6f1ef, internal_ApplyIndex_3_Lambda_Lambda_54_290fd,
    internal_ApplyIndex_4_Lambda_Lambda_54_026be, internal_ApplyIndex_4_Lambda_Lambda_54_8afdf,
    internal_ApplyIndex_9_Lambda_Lambda_54_b9740,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::print_mode;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, AutodetectTypePrinter_Float32, AutodetectTypePrinter_WasmOpcode,
    AutodetectTypePrinter_array_Simd128_2, AutodetectTypePrinter_array_Simd128_3, AutodetectTypePrinter_bool,
    AutodetectTypePrinter_i32, AutodetectTypePrinter_u8, AutodetectTypePrinter_vector_u8, CustomPrinter,
    IntegralPrinter,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTestInfo {
    pub suite_name: string,
    pub test_name: string,
    pub file: string,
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
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).suite_name, &raw const (*p1).suite_name);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).test_name, &raw const (*p1).test_name);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn internal_ctor_BasicTestInfo_ref_c7ff6(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).suite_name, &raw mut (*p1).suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).test_name, &raw mut (*p1).test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).file);
        string::dtor(&raw mut (*this).test_name);
        string::dtor(&raw mut (*this).suite_name);
    }
}

// Initial base class. No custom domain, no seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_string {
    pub _empty: u8,
}

impl DefaultRegistrationBase_string {
    #[inline]
    pub unsafe fn GetDomains(ret: *mut Domain_tuple_string, this: Self) {
        *ret = {
            rt::large_temp!(t_2, ArbitraryImpl_string);
            rt::large_temp!(t_1, AggregateOfImpl_tuple_string_0_cf4a);
            TupleOf_ArbitraryImpl_string(t_1.p(), {
                Arbitrary_string(t_2.p());
                t_2.live()
            });
            Domain_tuple_string::new_a3ca(t_1.live() as *mut DomainBase_7be0)
        };
    }
}

// A custom domain was specified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    pub domains_: Domain_tuple_i32_i32_vector_u8_bool,
}

impl rt::Destroy for RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::dtor(this)
    }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_i32_i32_vector_u8_bool::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_i32_i32_vector_u8_bool::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_i32_i32_vector_u8 {
    pub domains_: Domain_tuple_i32_i32_vector_u8,
}

impl rt::Destroy for RegistrationWithDomainsBase_i32_i32_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_i32_i32_vector_u8) {
        RegistrationWithDomainsBase_i32_i32_vector_u8::dtor(this)
    }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_i32_i32_vector_u8::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_i32_i32_vector_u8::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_i32 {
    pub domains_: Domain_tuple_i32,
}

impl rt::Destroy for RegistrationWithDomainsBase_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_i32) { RegistrationWithDomainsBase_i32::dtor(this) }
}

impl RegistrationWithDomainsBase_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_i32::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_i32::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    pub domains_: Domain_7d8e,
}

impl rt::Destroy for RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1) {
        RegistrationWithDomainsBase_array_Simd128_4_dfa1::dtor(this)
    }
}

impl RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_7d8e::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_7d8e::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_set_i32_set_i32 {
    pub domains_: Domain_tuple_set_i32_set_i32,
}

impl rt::Destroy for RegistrationWithDomainsBase_set_i32_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_set_i32_set_i32) {
        RegistrationWithDomainsBase_set_i32_set_i32::dtor(this)
    }
}

impl RegistrationWithDomainsBase_set_i32_set_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_set_i32_set_i32::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_set_i32_set_i32::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_string_string {
    pub domains_: Domain_tuple_string_string,
}

impl rt::Destroy for RegistrationWithDomainsBase_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_string) {
        RegistrationWithDomainsBase_string_string::dtor(this)
    }
}

impl RegistrationWithDomainsBase_string_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_string_string::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_string_string::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_string_Flags_vector_u8 {
    pub domains_: Domain_tuple_string_Flags_vector_u8,
}

impl rt::Destroy for RegistrationWithDomainsBase_string_Flags_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_Flags_vector_u8) {
        RegistrationWithDomainsBase_string_Flags_vector_u8::dtor(this)
    }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_string_Flags_vector_u8::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_string_Flags_vector_u8::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_string_Flags_vector_u16 {
    pub domains_: Domain_tuple_string_Flags_vector_u16,
}

impl rt::Destroy for RegistrationWithDomainsBase_string_Flags_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string_Flags_vector_u16) {
        RegistrationWithDomainsBase_string_Flags_vector_u16::dtor(this)
    }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_string_Flags_vector_u16::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_string_Flags_vector_u16::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_string {
    pub domains_: Domain_tuple_string,
}

impl rt::Destroy for RegistrationWithDomainsBase_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_string) { RegistrationWithDomainsBase_string::dtor(this) }
}

impl RegistrationWithDomainsBase_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_string::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_string::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_vector_i32_i32 {
    pub domains_: Domain_tuple_vector_i32_i32,
}

impl rt::Destroy for RegistrationWithDomainsBase_vector_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_vector_i32_i32) {
        RegistrationWithDomainsBase_vector_i32_i32::dtor(this)
    }
}

impl RegistrationWithDomainsBase_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_vector_i32_i32::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_vector_i32_i32::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_vector_Module {
    pub domains_: Domain_tuple_vector_Module,
}

impl rt::Destroy for RegistrationWithDomainsBase_vector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_vector_Module) {
        RegistrationWithDomainsBase_vector_Module::dtor(this)
    }
}

impl RegistrationWithDomainsBase_vector_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_vector_Module::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_vector_Module::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_ModuleGraphSpec {
    pub domains_: Domain_tuple_ModuleGraphSpec,
}

impl rt::Destroy for RegistrationWithDomainsBase_ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_ModuleGraphSpec) {
        RegistrationWithDomainsBase_ModuleGraphSpec::dtor(this)
    }
}

impl RegistrationWithDomainsBase_ModuleGraphSpec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_ModuleGraphSpec::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_ModuleGraphSpec::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_dd45 {
    pub domains_: Domain_e303,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_dd45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_dd45) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_dd45 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_e303::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_e303::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    pub domains_: Domain_tuple_WasmOpcode_Float32_Float32,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_WasmOpcode_Float32_Float32::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_WasmOpcode_Float32_Float32::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_Float32 {
    pub domains_: Domain_tuple_WasmOpcode_Float32,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_Float32) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_tuple_WasmOpcode_Float32::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_tuple_WasmOpcode_Float32::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_749c {
    pub domains_: Domain_5b9d,
}

impl rt::Destroy for RegistrationWithDomainsBase_WasmOpcode_749c {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_WasmOpcode_749c) {
        RegistrationWithDomainsBase_WasmOpcode_749c::dtor(this)
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_749c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        Domain_5b9d::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_5b9d::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_4d8f {
    pub domains_: Domain_e5c6,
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
        Domain_e5c6::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_e5c6::dtor(&raw mut (*this).domains_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_WasmOpcode_4194 {
    pub domains_: Domain_38bd,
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
        Domain_38bd::ctor(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Domain_38bd::dtor(&raw mut (*this).domains_); }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_i32_i32_vector_u8_bool {
        &raw const (*this).domains_
    }
}

impl RegistrationWithDomainsBase_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_i32_i32_vector_u8 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_i32 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_i32 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_7d8e { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_set_i32_set_i32 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_set_i32_set_i32 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_string_string {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_string_string { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_string_Flags_vector_u8 {
        &raw const (*this).domains_
    }
}

impl RegistrationWithDomainsBase_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_string_Flags_vector_u16 {
        &raw const (*this).domains_
    }
}

impl RegistrationWithDomainsBase_string {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_string { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_vector_i32_i32 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_vector_i32_i32 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_vector_Module {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_vector_Module { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_ModuleGraphSpec {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_ModuleGraphSpec { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_WasmOpcode_dd45 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_e303 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_WasmOpcode_Float32_Float32 {
        &raw const (*this).domains_
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_tuple_WasmOpcode_Float32 {
        &raw const (*this).domains_
    }
}

impl RegistrationWithDomainsBase_WasmOpcode_749c {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_5b9d { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_WasmOpcode_4d8f {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_e5c6 { &raw const (*this).domains_ }
}

impl RegistrationWithDomainsBase_WasmOpcode_4194 {
    #[inline]
    pub unsafe fn GetDomains(this: *const Self) -> *const Domain_38bd { &raw const (*this).domains_ }
}

// Seeds were specified. It derived from the existing base to augment it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase_3f8a {
    pub base: RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase_3f8a {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase_3f8a) { RegistrationWithSeedsBase_3f8a::dtor(this) }
}

impl RegistrationWithSeedsBase_3f8a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            p1 as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
        );
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::dtor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase_16a1 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_dd45,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase_16a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase_16a1) { RegistrationWithSeedsBase_16a1::dtor(this) }
}

impl RegistrationWithSeedsBase_16a1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
        );
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_dd45::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase_37f5 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase_37f5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase_37f5) { RegistrationWithSeedsBase_37f5::dtor(this) }
}

impl RegistrationWithSeedsBase_37f5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
        );
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::dtor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase_1e2f {
    pub base: RegistrationWithDomainsBase_WasmOpcode_Float32,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase_1e2f {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase_1e2f) { RegistrationWithSeedsBase_1e2f::dtor(this) }
}

impl RegistrationWithSeedsBase_1e2f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
        );
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_Float32::dtor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase_6c44 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_4194,
    pub seeds_: vector_CopyableAny,
}

impl rt::Destroy for RegistrationWithSeedsBase_6c44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase_6c44) { RegistrationWithSeedsBase_6c44::dtor(this) }
}

impl RegistrationWithSeedsBase_6c44 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_WasmOpcode_4194::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
            p1 as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
        );
        (*this).seeds_ = vector_CopyableAny::new_vector_CopyableAny_ref(&raw mut (*p1).seeds_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CopyableAny::dtor(&raw mut (*this).seeds_);
        RegistrationWithDomainsBase_WasmOpcode_4194::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4194);
    }
}

impl RegistrationWithSeedsBase_3f8a {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    ) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl RegistrationWithSeedsBase_16a1 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_dd45(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl RegistrationWithSeedsBase_37f5 {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl RegistrationWithSeedsBase_1e2f {
    #[inline]
    pub unsafe fn ctor_RegistrationWithDomainsBase_WasmOpcode_Float32(
        this: *mut Self,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            base,
        );
        (*this).seeds_ = vector_CopyableAny::new();
    }
}

impl RegistrationWithSeedsBase_6c44 {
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
pub struct Registration_NoFixture_fn_fcce {
    pub test_info_: BasicTestInfo,
    pub target_function_: Option<unsafe fn(*const string, *const string)>,
}

impl rt::Destroy for Registration_NoFixture_fn_fcce {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_fcce) { Registration_NoFixture_fn_fcce::dtor(this) }
}

impl Registration_NoFixture_fn_fcce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_NoFixture_fn_61b4 {
    pub base: RegistrationWithDomainsBase_string_string,
    pub test_info_: BasicTestInfo,
    pub target_function_: Option<unsafe fn(*const string, *const string)>,
}

impl rt::Destroy for Registration_NoFixture_fn_61b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_61b4) { Registration_NoFixture_fn_61b4::dtor(this) }
}

impl Registration_NoFixture_fn_61b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_string_string::dtor(this as *mut RegistrationWithDomainsBase_string_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_NoFixture_fn_d06d {
    pub test_info_: BasicTestInfo,
    pub target_function_: Option<unsafe fn(*mut string)>,
}

impl rt::Destroy for Registration_NoFixture_fn_d06d {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_d06d) { Registration_NoFixture_fn_d06d::dtor(this) }
}

impl Registration_NoFixture_fn_d06d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_NoFixture_fn_3dd7 {
    pub test_info_: BasicTestInfo,
    pub target_function_: Option<unsafe fn(*mut vector_i32, i32)>,
}

impl rt::Destroy for Registration_NoFixture_fn_3dd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_3dd7) { Registration_NoFixture_fn_3dd7::dtor(this) }
}

impl Registration_NoFixture_fn_3dd7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_NoFixture_fn_204e {
    pub base: RegistrationWithDomainsBase_vector_i32_i32,
    pub test_info_: BasicTestInfo,
    pub target_function_: Option<unsafe fn(*mut vector_i32, i32)>,
}

impl rt::Destroy for Registration_NoFixture_fn_204e {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_NoFixture_fn_204e) { Registration_NoFixture_fn_204e::dtor(this) }
}

impl Registration_NoFixture_fn_204e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_vector_i32_i32::dtor(this as *mut RegistrationWithDomainsBase_vector_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_JSONTest_member_0a94 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_JSONTest_member_0a94 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_JSONTest_member_0a94) { Registration_JSONTest_member_0a94::dtor(this) }
}

impl Registration_JSONTest_member_0a94 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_JSONTest_member_1aff {
    pub base: RegistrationWithDomainsBase_string,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_JSONTest_member_1aff {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_JSONTest_member_1aff) { Registration_JSONTest_member_1aff::dtor(this) }
}

impl Registration_JSONTest_member_1aff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_string::dtor(this as *mut RegistrationWithDomainsBase_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_bda9 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_bda9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_bda9) { Registration_bda9::dtor(this) }
}

impl Registration_bda9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_168e {
    pub base: RegistrationWithDomainsBase_ModuleGraphSpec,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_168e {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_168e) { Registration_168e::dtor(this) }
}

impl Registration_168e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_ModuleGraphSpec::dtor(this as *mut RegistrationWithDomainsBase_ModuleGraphSpec);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_8b3c {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_8b3c {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_8b3c) { Registration_8b3c::dtor(this) }
}

impl Registration_8b3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_181a {
    pub base: RegistrationWithDomainsBase_string_Flags_vector_u8,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_181a {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_181a) { Registration_181a::dtor(this) }
}

impl Registration_181a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_string_Flags_vector_u8::dtor(
            this as *mut RegistrationWithDomainsBase_string_Flags_vector_u8,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_e905 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_e905 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_e905) { Registration_e905::dtor(this) }
}

impl Registration_e905 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_a721 {
    pub base: RegistrationWithDomainsBase_string_Flags_vector_u16,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_a721 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_a721) { Registration_a721::dtor(this) }
}

impl Registration_a721 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_string_Flags_vector_u16::dtor(
            this as *mut RegistrationWithDomainsBase_string_Flags_vector_u16,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_5488 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_5488 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_5488) { Registration_5488::dtor(this) }
}

impl Registration_5488 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_a9a6 {
    pub base: RegistrationWithDomainsBase_set_i32_set_i32,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_a9a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_a9a6) { Registration_a9a6::dtor(this) }
}

impl Registration_a9a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_set_i32_set_i32::dtor(this as *mut RegistrationWithDomainsBase_set_i32_set_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_ec22 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_ec22 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_ec22) { Registration_ec22::dtor(this) }
}

impl Registration_ec22 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_f95d {
    pub base: RegistrationWithDomainsBase_i32,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_f95d {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_f95d) { Registration_f95d::dtor(this) }
}

impl Registration_f95d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_i32::dtor(this as *mut RegistrationWithDomainsBase_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_b0f0 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_b0f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_b0f0) { Registration_b0f0::dtor(this) }
}

impl Registration_b0f0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_97c5 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_Float32,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_97c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_97c5) { Registration_97c5::dtor(this) }
}

impl Registration_97c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_Float32::dtor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_236f {
    pub base: RegistrationWithSeedsBase_1e2f,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_236f {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_236f) { Registration_236f::dtor(this) }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase_1e2f::ctor(
            this as *mut RegistrationWithSeedsBase_1e2f,
            p1 as *mut RegistrationWithSeedsBase_1e2f,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase_1e2f::dtor(this as *mut RegistrationWithSeedsBase_1e2f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_be76 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_be76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_be76) { Registration_be76::dtor(this) }
}

impl Registration_be76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_3a70 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_3a70 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_3a70) { Registration_3a70::dtor(this) }
}

impl Registration_3a70 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::dtor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_93e9 {
    pub base: RegistrationWithSeedsBase_37f5,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_93e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_93e9) { Registration_93e9::dtor(this) }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase_37f5::ctor(
            this as *mut RegistrationWithSeedsBase_37f5,
            p1 as *mut RegistrationWithSeedsBase_37f5,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase_37f5::dtor(this as *mut RegistrationWithSeedsBase_37f5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_e44f {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_e44f {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_e44f) { Registration_e44f::dtor(this) }
}

impl Registration_e44f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_8f4b {
    pub base: RegistrationWithDomainsBase_array_Simd128_4_dfa1,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_8f4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_8f4b) { Registration_8f4b::dtor(this) }
}

impl Registration_8f4b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_array_Simd128_4_dfa1::dtor(
            this as *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_45ce {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_45ce {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_45ce) { Registration_45ce::dtor(this) }
}

impl Registration_45ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_2465 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_dd45,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_2465 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_2465) { Registration_2465::dtor(this) }
}

impl Registration_2465 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_dd45::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_230c {
    pub base: RegistrationWithSeedsBase_16a1,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_230c {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_230c) { Registration_230c::dtor(this) }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase_16a1::ctor(
            this as *mut RegistrationWithSeedsBase_16a1,
            p1 as *mut RegistrationWithSeedsBase_16a1,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase_16a1::dtor(this as *mut RegistrationWithSeedsBase_16a1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_c0f4 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_c0f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_c0f4) { Registration_c0f4::dtor(this) }
}

impl Registration_c0f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_2ba0 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_749c,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_2ba0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_2ba0) { Registration_2ba0::dtor(this) }
}

impl Registration_2ba0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_749c::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_749c);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_14c9 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_14c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_14c9) { Registration_14c9::dtor(this) }
}

impl Registration_14c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_3564 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_4d8f,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_3564 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_3564) { Registration_3564::dtor(this) }
}

impl Registration_3564 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_4d8f::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4d8f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_7916 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_7916 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_7916) { Registration_7916::dtor(this) }
}

impl Registration_7916 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_b262 {
    pub base: RegistrationWithDomainsBase_WasmOpcode_4194,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_b262 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_b262) { Registration_b262::dtor(this) }
}

impl Registration_b262 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_WasmOpcode_4194::dtor(this as *mut RegistrationWithDomainsBase_WasmOpcode_4194);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_c06f {
    pub base: RegistrationWithSeedsBase_6c44,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_c06f {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_c06f) { Registration_c06f::dtor(this) }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase_6c44::ctor(
            this as *mut RegistrationWithSeedsBase_6c44,
            p1 as *mut RegistrationWithSeedsBase_6c44,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase_6c44::dtor(this as *mut RegistrationWithSeedsBase_6c44);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_a3a5 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_a3a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_a3a5) { Registration_a3a5::dtor(this) }
}

impl Registration_a3a5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_53ff {
    pub base: RegistrationWithDomainsBase_vector_Module,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_53ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_53ff) { Registration_53ff::dtor(this) }
}

impl Registration_53ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_vector_Module::dtor(this as *mut RegistrationWithDomainsBase_vector_Module);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_040b {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_040b {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_040b) { Registration_040b::dtor(this) }
}

impl Registration_040b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_78b3 {
    pub base: RegistrationWithDomainsBase_i32_i32_vector_u8,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_78b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_78b3) { Registration_78b3::dtor(this) }
}

impl Registration_78b3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_i32_i32_vector_u8::dtor(this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_5795 {
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_5795 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_5795) { Registration_5795::dtor(this) }
}

impl Registration_5795 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicTestInfo::dtor(&raw mut (*this).test_info_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_338b {
    pub base: RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_338b {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_338b) { Registration_338b::dtor(this) }
}

impl Registration_338b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::dtor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_06c6 {
    pub base: RegistrationWithSeedsBase_3f8a,
    pub test_info_: BasicTestInfo,
    pub target_function_: rt::MemberFn,
}

impl rt::Destroy for Registration_06c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration_06c6) { Registration_06c6::dtor(this) }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase_3f8a::ctor(
            this as *mut RegistrationWithSeedsBase_3f8a,
            p1 as *mut RegistrationWithSeedsBase_3f8a,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, &raw mut (*p1).test_info_);
        (*this).target_function_ = (*p1).target_function_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicTestInfo::dtor(&raw mut (*this).test_info_);
        RegistrationWithSeedsBase_3f8a::dtor(this as *mut RegistrationWithSeedsBase_3f8a);
    }
}

impl Registration_NoFixture_fn_fcce {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*const string, *const string)>,
    ) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_d06d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: Option<unsafe fn(*mut string)>) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_3dd7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*mut vector_i32, i32)>,
    ) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_JSONTest_member_0a94 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_bda9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_8b3c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_e905 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_5488 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_ec22 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_b0f0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_be76 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_e44f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_45ce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_c0f4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_14c9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_7916 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_a3a5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_040b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_5795 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, info: *mut BasicTestInfo, target_function: rt::MemberFn) {
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_fcce {
    // Registers domains for a property function as a `TupleOf` individual
    // domains. This is useful when the domains are specified indirectly, e.g.,
    // when they are returned from a helper function. For example:
    //
    // auto StringAndIndex(int size) {
    //   return TupleOf(String().WithSize(size), InRange(0, size - 1));
    // }
    //
    // void MyProperty(std::string s, int i) { ... }
    // FUZZ_TEST(MySuite, MyProperty).WithDomains(StringAndIndex(10));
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
            Registration_NoFixture_fn_61b4::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_string_string {
                    domains_: Domain_tuple_string_string::new_e596(domain as *mut DomainBase_49a0),
                };
                t_2.live()
            });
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
            rt::temp!(t_2, RegistrationWithDomainsBase_vector_i32_i32);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_NoFixture_fn_204e::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_vector_i32_i32 {
                    domains_: Domain_tuple_vector_i32_i32::new_ffb7(domain as *mut DomainBase_052d),
                };
                t_2.live()
            });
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
            rt::temp!(t_2, RegistrationWithDomainsBase_string);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_JSONTest_member_1aff::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_string {
                    domains_: Domain_tuple_string::new_095a(domain as *mut DomainBase_0ac7),
                };
                t_2.live()
            });
        }
    }
}

impl Registration_bda9 {
    #[inline]
    pub unsafe fn WithDomains_f7c5(ret: *mut Registration_168e, this: *mut Self, domain: *mut AggregateOfImpl_c116) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_ModuleGraphSpec);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_168e::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_ModuleGraphSpec {
                    domains_: Domain_tuple_ModuleGraphSpec::new_b4b2(domain as *mut DomainBase_adc5),
                };
                t_2.live()
            });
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
            Registration_181a::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_string_Flags_vector_u8 {
                    domains_: Domain_tuple_string_Flags_vector_u8::new_56a7(domain as *mut DomainBase_e618),
                };
                t_2.live()
            });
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
            Registration_a721::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_string_Flags_vector_u16 {
                    domains_: Domain_tuple_string_Flags_vector_u16::new_42dc(domain as *mut DomainBase_2799),
                };
                t_2.live()
            });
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
            Registration_a9a6::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_set_i32_set_i32 {
                    domains_: Domain_tuple_set_i32_set_i32::new_cd39(domain as *mut DomainBase_04c2),
                };
                t_2.live()
            });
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
            rt::temp!(t_2, RegistrationWithDomainsBase_i32);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_f95d::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_i32 {
                    domains_: Domain_tuple_i32::new_29c5(domain as *mut DomainBase_7ff8),
                };
                t_2.live()
            });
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
            Registration_97c5::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_Float32 {
                    domains_: Domain_tuple_WasmOpcode_Float32::new_bf92(domain as *mut DomainBase_10e0),
                };
                t_2.live()
            });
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
            Registration_3a70::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_Float32_Float32 {
                    domains_: Domain_tuple_WasmOpcode_Float32_Float32::new_b791(domain as *mut DomainBase_4868),
                };
                t_2.live()
            });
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
            Registration_8f4b::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_array_Simd128_4_dfa1 {
                    domains_: Domain_7d8e::new_2671(domain as *mut DomainBase_29c2),
                };
                t_2.live()
            });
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
            Registration_2465::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_dd45 {
                    domains_: Domain_e303::new_d2a5(domain as *mut DomainBase_f3e1),
                };
                t_2.live()
            });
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
            Registration_2ba0::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_749c {
                    domains_: Domain_5b9d::new_bff4(domain as *mut DomainBase_af1a),
                };
                t_2.live()
            });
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
            Registration_3564::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_4d8f {
                    domains_: Domain_e5c6::new_f1f8(domain as *mut DomainBase_b87e),
                };
                t_2.live()
            });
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
            Registration_b262::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_WasmOpcode_4194 {
                    domains_: Domain_38bd::new_25a6(domain as *mut DomainBase_d879),
                };
                t_2.live()
            });
        }
    }
}

impl Registration_a3a5 {
    #[inline]
    pub unsafe fn WithDomains_0da8(ret: *mut Registration_53ff, this: *mut Self, domain: *mut AggregateOfImpl_0512) {
        {
            rt::temp!(t_1, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_vector_Module);
            BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_1.p(), &raw mut (*this).test_info_);
            Registration_53ff::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_vector_Module {
                    domains_: Domain_tuple_vector_Module::new_e3bf(domain as *mut DomainBase_58c0),
                };
                t_2.live()
            });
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
            Registration_78b3::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_i32_i32_vector_u8 {
                    domains_: Domain_tuple_i32_i32_vector_u8::new_ffe3(domain as *mut DomainBase_2360),
                };
                t_2.live()
            });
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
            Registration_338b::ctor(ret, t_1.live(), (*this).target_function_, {
                *t_2.p() = RegistrationWithDomainsBase_i32_i32_vector_u8_bool {
                    domains_: Domain_tuple_i32_i32_vector_u8_bool::new_b7cd(domain as *mut DomainBase_dc40),
                };
                t_2.live()
            });
        }
    }
}

impl Registration_NoFixture_fn_fcce {
    // Registers a domain for each parameter of the property function. This is the
    // recommended approach when domains are explicitly listed as part of the fuzz
    // test definition. For example:
    //
    // void MyProperty(std::string s, int n) { ... }
    // FUZZ_TEST(MySuite, MyProperty).WithDomains(String(), Positive<int>());
    #[inline]
    pub unsafe fn WithDomains_a59a(
        ret: *mut Registration_NoFixture_fn_61b4,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
        domains_2: *mut SequenceContainerOfImpl_string_InRangeImpl_i8,
    ) {
        {
            rt::large_temp!(t_2, SequenceContainerOfImpl_string_InRangeImpl_i8);
            rt::large_temp!(t_3, SequenceContainerOfImpl_string_InRangeImpl_i8);
            rt::large_temp!(t_1, AggregateOfImpl_ef16);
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
    pub unsafe fn WithDomains_fd05(
        ret: *mut Registration_NoFixture_fn_204e,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
        domains_2: *mut InRangeImpl_i32,
    ) {
        {
            rt::large_temp!(t_2, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32);
            rt::large_temp!(t_3, InRangeImpl_i32);
            rt::large_temp!(t_1, AggregateOfImpl_85b5);
            TupleOf_20a3(
                t_1.p(),
                {
                    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32::internal_ctor_SequenceContainerOfImpl_vector_i32_InRangeImpl__777b6(t_2.p(), domains);
                    t_2.live()
                },
                {
                    InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_3.p(), domains_2);
                    t_3.live()
                },
            );
            Self::WithDomains_7cdd(ret, this, t_1.live());
        }
    }
}

impl Registration_JSONTest_member_0a94 {
    #[inline]
    pub unsafe fn WithDomains_MapImpl_fn_Domain_Value(
        ret: *mut Registration_JSONTest_member_1aff,
        this: *mut Self,
        domains: *mut MapImpl_fn_Domain_Value,
    ) {
        {
            rt::large_temp!(t_2, MapImpl_fn_Domain_Value);
            rt::large_temp!(t_1, AggregateOfImpl_tuple_string_0_4be0);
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
    pub unsafe fn WithDomains_0eb6(
        ret: *mut Registration_168e,
        this: *mut Self,
        domains: *mut AggregateOfImpl_ModuleGraphSpec_b23a,
    ) {
        {
            rt::large_temp!(t_2, AggregateOfImpl_ModuleGraphSpec_b23a);
            rt::large_temp!(t_1, AggregateOfImpl_c116);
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
    pub unsafe fn WithDomains_0d0b(
        ret: *mut Registration_181a,
        this: *mut Self,
        domains: *mut InGrammarImpl_PatternNode,
        domains_2: *mut Domain_Flags,
        domains_3: *mut Domain_vector_u8,
    ) {
        {
            rt::temp!(t_4, InGrammarImpl_PatternNode);
            rt::temp!(t_2, Domain_Flags);
            rt::temp!(t_3, Domain_vector_u8);
            rt::large_temp!(t_1, AggregateOfImpl_fd18);
            TupleOf_edb5(
                t_1.p(),
                {
                    *t_4.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(domains);
                    t_4.live()
                },
                {
                    Domain_Flags::ctor(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain_vector_u8::ctor(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_1b71(ret, this, t_1.live());
        }
    }
}

impl Registration_e905 {
    #[inline]
    pub unsafe fn WithDomains_d7a7(
        ret: *mut Registration_a721,
        this: *mut Self,
        domains: *mut InGrammarImpl_PatternNode,
        domains_2: *mut Domain_Flags,
        domains_3: *mut Domain_vector_u16,
    ) {
        {
            rt::temp!(t_4, InGrammarImpl_PatternNode);
            rt::temp!(t_2, Domain_Flags);
            rt::temp!(t_3, Domain_vector_u16);
            rt::large_temp!(t_1, AggregateOfImpl_6a30);
            TupleOf_7fab(
                t_1.p(),
                {
                    *t_4.p() = InGrammarImpl_PatternNode::new_InGrammarImpl_PatternNode_ref(domains);
                    t_4.live()
                },
                {
                    Domain_Flags::ctor(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain_vector_u16::ctor(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_6ed6(ret, this, t_1.live());
        }
    }
}

impl Registration_5488 {
    #[inline]
    pub unsafe fn WithDomains_6c8c(
        ret: *mut Registration_a9a6,
        this: *mut Self,
        domains: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        domains_2: *mut AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ) {
        {
            rt::large_temp!(t_2, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
            rt::large_temp!(t_3, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
            rt::large_temp!(t_1, AggregateOfImpl_0700);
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
    pub unsafe fn WithDomains_InRangeImpl_i32(
        ret: *mut Registration_f95d,
        this: *mut Self,
        domains: *mut InRangeImpl_i32,
    ) {
        {
            rt::large_temp!(t_2, InRangeImpl_i32);
            rt::large_temp!(t_1, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32);
            TupleOf_InRangeImpl_i32(t_1.p(), {
                InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_2.p(), domains);
                t_2.live()
            });
            Self::WithDomains_InRangeImpl_i32_AggregateOfImpl_tuple_i32_0_InRangeImpl_i32(ret, this, t_1.live());
        }
    }
}

impl Registration_b0f0 {
    #[inline]
    pub unsafe fn WithDomains_5852(
        ret: *mut Registration_97c5,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut Domain_Float32,
    ) {
        {
            rt::temp!(t_3, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain_Float32);
            rt::large_temp!(t_1, AggregateOfImpl_501d);
            TupleOf_c1b0(
                t_1.p(),
                {
                    *t_3.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_3.live()
                },
                {
                    Domain_Float32::ctor(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::WithDomains_b9a2(ret, this, t_1.live());
        }
    }
}

impl Registration_be76 {
    #[inline]
    pub unsafe fn WithDomains_d8da(
        ret: *mut Registration_3a70,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut Domain_Float32,
        domains_3: *mut Domain_Float32,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain_Float32);
            rt::temp!(t_3, Domain_Float32);
            rt::large_temp!(t_1, AggregateOfImpl_fdc7);
            TupleOf_adfa(
                t_1.p(),
                {
                    *t_4.p() = ElementOfImpl_WasmOpcode::new(domains);
                    t_4.live()
                },
                {
                    Domain_Float32::ctor(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    Domain_Float32::ctor(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::WithDomains_2578(ret, this, t_1.live());
        }
    }
}

impl Registration_e44f {
    #[inline]
    pub unsafe fn WithDomains_623b(
        ret: *mut Registration_8f4b,
        this: *mut Self,
        domains: *mut AggregateOfImpl_array_Simd128_4_f915,
        domains_2: *mut Domain_FuzzExtMulPairwiseTree,
        domains_3: *mut InRangeImpl_i32,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::large_temp!(t_2, AggregateOfImpl_array_Simd128_4_f915);
            rt::temp!(t_3, Domain_FuzzExtMulPairwiseTree);
            rt::large_temp!(t_4, InRangeImpl_i32);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::large_temp!(t_1, AggregateOfImpl_0eec);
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
                    Domain_FuzzExtMulPairwiseTree::ctor(t_3.p(), domains_2);
                    t_3.live()
                },
                {
                    InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_4.p(), domains_3);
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
    pub unsafe fn WithDomains_db32(
        ret: *mut Registration_2465,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut AggregateOfImpl_array_Simd128_3_fe02,
        domains_3: *mut InRangeImpl_i32,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::large_temp!(t_2, AggregateOfImpl_array_Simd128_3_fe02);
            rt::large_temp!(t_3, InRangeImpl_i32);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::large_temp!(t_1, AggregateOfImpl_a0e1);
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
                    InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_3.p(), domains_3);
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
    pub unsafe fn WithDomains_ac4c(
        ret: *mut Registration_2ba0,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut ElementOfImpl_WasmOpcode,
        domains_3: *mut Domain_Simd128,
        domains_4: *mut FilterImpl_vector_FuzzBinopOp,
    ) {
        {
            rt::temp!(t_4, ElementOfImpl_WasmOpcode);
            rt::temp!(t_5, ElementOfImpl_WasmOpcode);
            rt::temp!(t_2, Domain_Simd128);
            rt::large_temp!(t_3, FilterImpl_vector_FuzzBinopOp);
            rt::large_temp!(t_1, AggregateOfImpl_860a);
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
                    Domain_Simd128::ctor(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    FilterImpl_vector_FuzzBinopOp::internal_ctor_FilterImpl_vector_FuzzBinopOp_ref_e573e(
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
        domains_11: *mut InRangeImpl_i32,
        domains_12: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_10, ElementOfImpl_WasmOpcode);
            rt::temp!(t_11, ElementOfImpl_WasmOpcode);
            rt::temp!(t_12, ElementOfImpl_WasmOpcode);
            rt::large_temp!(t_2, AggregateOfImpl_array_Simd128_4_f915);
            rt::large_temp!(t_3, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_4, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_5, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_6, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_7, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_8, AggregateOfImpl_array_u8_16_0_89f1);
            rt::large_temp!(t_9, InRangeImpl_i32);
            rt::temp!(t_13, ArbitraryImpl_bool);
            rt::large_temp!(t_1, AggregateOfImpl_aa58);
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
                    InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_9.p(), domains_11);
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
    pub unsafe fn WithDomains_6a81(
        ret: *mut Registration_b262,
        this: *mut Self,
        domains: *mut ElementOfImpl_WasmOpcode,
        domains_2: *mut ElementOfImpl_WasmOpcode,
        domains_3: *mut ElementOfImpl_WasmOpcode,
        domains_4: *mut ElementOfImpl_WasmOpcode,
        domains_5: *mut AggregateOfImpl_array_Simd128_2_fa4c,
        domains_6: *mut OneOfImpl_2538,
        domains_7: *mut InRangeImpl_u8,
        domains_8: *mut InRangeImpl_i32,
        domains_9: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_6, ElementOfImpl_WasmOpcode);
            rt::temp!(t_7, ElementOfImpl_WasmOpcode);
            rt::temp!(t_8, ElementOfImpl_WasmOpcode);
            rt::temp!(t_9, ElementOfImpl_WasmOpcode);
            rt::large_temp!(t_2, AggregateOfImpl_array_Simd128_2_fa4c);
            rt::large_temp!(t_3, OneOfImpl_2538);
            rt::large_temp!(t_4, InRangeImpl_u8);
            rt::large_temp!(t_5, InRangeImpl_i32);
            rt::temp!(t_10, ArbitraryImpl_bool);
            rt::large_temp!(t_1, AggregateOfImpl_0be6);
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
                    InRangeImpl_u8::internal_ctor_InRangeImpl_u8_ref_1af5f(t_4.p(), domains_7);
                    t_4.live()
                },
                {
                    InRangeImpl_i32::internal_ctor_InRangeImpl_i32_ref_7193b(t_5.p(), domains_8);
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
    pub unsafe fn WithDomains_6e39(
        ret: *mut Registration_53ff,
        this: *mut Self,
        domains: *mut SequenceContainerOfImpl_vector_Module_Domain_Module,
    ) {
        {
            rt::large_temp!(t_2, SequenceContainerOfImpl_vector_Module_Domain_Module);
            rt::large_temp!(t_1, AggregateOfImpl_0512);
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
    pub unsafe fn WithDomains_240a(
        ret: *mut Registration_78b3,
        this: *mut Self,
        domains: *mut ArbitraryImpl_i32,
        domains_2: *mut ArbitraryImpl_i32,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ) {
        {
            rt::temp!(t_3, ArbitraryImpl_i32);
            rt::temp!(t_4, ArbitraryImpl_i32);
            rt::large_temp!(t_2, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
            rt::large_temp!(t_1, AggregateOfImpl_daa3);
            TupleOf_fba5(
                t_1.p(),
                {
                    *t_3.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(domains);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(domains_2);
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
    pub unsafe fn WithDomains_0ea5(
        ret: *mut Registration_338b,
        this: *mut Self,
        domains: *mut ArbitraryImpl_i32,
        domains_2: *mut ArbitraryImpl_i32,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
        domains_4: *mut ArbitraryImpl_bool,
    ) {
        {
            rt::temp!(t_3, ArbitraryImpl_i32);
            rt::temp!(t_4, ArbitraryImpl_i32);
            rt::large_temp!(t_2, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8);
            rt::temp!(t_5, ArbitraryImpl_bool);
            rt::large_temp!(t_1, AggregateOfImpl_a415);
            TupleOf_64ad(
                t_1.p(),
                {
                    *t_3.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(domains);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImpl_i32::new_ArbitraryImpl_i32_ref(domains_2);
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

impl Registration_236f {
    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_WasmOpcode_Float32, status: *const Status) {
        {
            rt::temp!(t_1, string);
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
            )
        };
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = Registration_236f_ReportBadSeed_Lambda_185 { seed, first: true };
        internal_ApplyIndex_2_Lambda_Lambda_54_6f1ef(Registration_236f_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_WasmOpcode_Float32_Float32, status: *const Status) {
        {
            rt::temp!(t_1, string);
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
            )
        };
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = Registration_93e9_ReportBadSeed_Lambda_185 { seed, first: true };
        internal_ApplyIndex_3_Lambda_Lambda_54_290fd(Registration_93e9_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_WasmOpcode_7741, status: *const Status) {
        {
            rt::temp!(t_1, string);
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
            )
        };
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = Registration_230c_ReportBadSeed_Lambda_185 { seed, first: true };
        internal_ApplyIndex_4_Lambda_Lambda_54_8afdf(Registration_230c_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_WasmOpcode_25df, status: *const Status) {
        {
            rt::temp!(t_1, string);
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
            )
        };
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = Registration_c06f_ReportBadSeed_Lambda_185 { seed, first: true };
        internal_ApplyIndex_9_Lambda_Lambda_54_b9740(Registration_c06f_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn ReportBadSeed(this: *mut Self, seed: *const tuple_i32_i32_vector_u8_bool, status: *const Status) {
        {
            rt::temp!(t_1, string);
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
            )
        };
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = Registration_06c6_ReportBadSeed_Lambda_185 { seed, first: true };
        internal_ApplyIndex_4_Lambda_Lambda_54_026be(Registration_06c6_ReportBadSeed_Lambda_193 {
            print_one_arg: &raw mut print_one_arg,
        });
        FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_c06f_ReportBadSeed_Lambda_185 {
    pub seed: *const tuple_WasmOpcode_25df,
    pub first: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_06c6_ReportBadSeed_Lambda_185 {
    pub seed: *const tuple_i32_i32_vector_u8_bool,
    pub first: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_93e9_ReportBadSeed_Lambda_185 {
    pub seed: *const tuple_WasmOpcode_Float32_Float32,
    pub first: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_230c_ReportBadSeed_Lambda_185 {
    pub seed: *const tuple_WasmOpcode_7741,
    pub first: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_236f_ReportBadSeed_Lambda_185 {
    pub seed: *const tuple_WasmOpcode_Float32,
    pub first: bool,
}

impl Registration_236f_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *mut Self, I: integral_constant_usize_0) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_0_WasmOpcode_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *mut Self, I: integral_constant_usize_1) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_Float32(),
            get_1_WasmOpcode_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_93e9_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *mut Self, I: integral_constant_usize_0) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_0_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *mut Self, I: integral_constant_usize_1) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_Float32(),
            get_1_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *mut Self, I: integral_constant_usize_2) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::PrintUserValue_Float32_void(
            &mut AutodetectTypePrinter_Float32(),
            get_2_WasmOpcode_Float32_Float32_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_230c_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *mut Self, I: integral_constant_usize_0) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_0_WasmOpcode_2125((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *mut Self, I: integral_constant_usize_1) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_3(
            &mut AutodetectTypePrinter_array_Simd128_3(),
            get_1_WasmOpcode_e792((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *mut Self, I: integral_constant_usize_2) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_i32(),
            *get_2_WasmOpcode_1d74((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *mut Self, I: integral_constant_usize_3) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_bool(),
            *get_3_WasmOpcode_65ee((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_c06f_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *mut Self, I: integral_constant_usize_0) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_0_WasmOpcode_5943((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *mut Self, I: integral_constant_usize_1) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_1_WasmOpcode_d378((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *mut Self, I: integral_constant_usize_2) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_2_WasmOpcode_5758((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *mut Self, I: integral_constant_usize_3) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_WasmOpcode(
            &AutodetectTypePrinter_WasmOpcode(),
            *get_3_WasmOpcode_41f5((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_4(this: *mut Self, I: integral_constant_usize_4) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::PrintUserValue_array_Simd128_2(
            &mut AutodetectTypePrinter_array_Simd128_2(),
            get_4_WasmOpcode_801e((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_5(this: *mut Self, I: integral_constant_usize_5) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_i32(),
            *get_5_WasmOpcode_60be((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_6(this: *mut Self, I: integral_constant_usize_6) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_u8(
            &AutodetectTypePrinter_u8(),
            *get_6_WasmOpcode_5668((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_7(this: *mut Self, I: integral_constant_usize_7) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_i32(),
            *get_7_WasmOpcode_2695((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_8(this: *mut Self, I: integral_constant_usize_8) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_bool(),
            *get_8_WasmOpcode_1fe7((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

impl Registration_06c6_ReportBadSeed_Lambda_185 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *mut Self, I: integral_constant_usize_0) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_i32(),
            *get_0_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *mut Self, I: integral_constant_usize_1) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_i32(
            &AutodetectTypePrinter_i32(),
            *get_1_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *mut Self, I: integral_constant_usize_2) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectTypePrinter_vector_u8().PrintUserValue_vector_u8(
            get_2_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *mut Self, I: integral_constant_usize_3) {
        if !(*this).first {
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::PrintUserValue_bool(
            &AutodetectTypePrinter_bool(),
            *get_3_i32_i32_vector_u8_bool_1094((*this).seed),
            FormatRawSink::new_ostream_void(cerr.p()),
            print_mode::kHumanReadable,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_c06f_ReportBadSeed_Lambda_193 {
    pub print_one_arg: *mut Registration_c06f_ReportBadSeed_Lambda_185,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_230c_ReportBadSeed_Lambda_193 {
    pub print_one_arg: *mut Registration_230c_ReportBadSeed_Lambda_185,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_236f_ReportBadSeed_Lambda_193 {
    pub print_one_arg: *mut Registration_236f_ReportBadSeed_Lambda_185,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_93e9_ReportBadSeed_Lambda_193 {
    pub print_one_arg: *mut Registration_93e9_ReportBadSeed_Lambda_185,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration_06c6_ReportBadSeed_Lambda_193 {
    pub print_one_arg: *mut Registration_06c6_ReportBadSeed_Lambda_185,
}

impl Registration_236f_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_c4bb(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        Registration_236f_ReportBadSeed_Lambda_185::call_integral_constant_usize_0((*this).print_one_arg, I);
        Registration_236f_ReportBadSeed_Lambda_185::call_integral_constant_usize_1((*this).print_one_arg, I_2);
    }
}

impl Registration_93e9_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_1b37(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        Registration_93e9_ReportBadSeed_Lambda_185::call_integral_constant_usize_0((*this).print_one_arg, I);
        Registration_93e9_ReportBadSeed_Lambda_185::call_integral_constant_usize_1((*this).print_one_arg, I_2);
        Registration_93e9_ReportBadSeed_Lambda_185::call_integral_constant_usize_2((*this).print_one_arg, I_3);
    }
}

impl Registration_230c_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_a0d9(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        Registration_230c_ReportBadSeed_Lambda_185::call_integral_constant_usize_0((*this).print_one_arg, I);
        Registration_230c_ReportBadSeed_Lambda_185::call_integral_constant_usize_1((*this).print_one_arg, I_2);
        Registration_230c_ReportBadSeed_Lambda_185::call_integral_constant_usize_2((*this).print_one_arg, I_3);
        Registration_230c_ReportBadSeed_Lambda_185::call_integral_constant_usize_3((*this).print_one_arg, I_4);
    }
}

impl Registration_c06f_ReportBadSeed_Lambda_193 {
    #[inline]
    pub unsafe fn call_7975(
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
    ) {
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_0((*this).print_one_arg, I);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_1((*this).print_one_arg, I_2);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_2((*this).print_one_arg, I_3);
        Registration_c06f_ReportBadSeed_Lambda_185::call_integral_constant_usize_3((*this).print_one_arg, I_4);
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
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        Registration_06c6_ReportBadSeed_Lambda_185::call_integral_constant_usize_0((*this).print_one_arg, I);
        Registration_06c6_ReportBadSeed_Lambda_185::call_integral_constant_usize_1((*this).print_one_arg, I_2);
        Registration_06c6_ReportBadSeed_Lambda_185::call_integral_constant_usize_2((*this).print_one_arg, I_3);
        Registration_06c6_ReportBadSeed_Lambda_185::call_integral_constant_usize_3((*this).print_one_arg, I_4);
    }
}

impl Registration_97c5 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Registration_236f, this: *mut Self, seeds: Span_const_tuple_WasmOpcode_Float32) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_Float32);
            rt::temp!(t_3, RegistrationWithSeedsBase_1e2f);
            rt::temp!(t_1, Registration_236f);
            Registration_236f::ctor_BasicTestInfo(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase_1e2f::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32(t_3.p(), {
                        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor(
                            t_4.p(),
                            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
                        );
                        t_4.live()
                    });
                    t_3.live()
                },
            );
            Registration_236f::WithSeeds(ret, t_1.live(), seeds);
        }
    }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Self, this: *mut Self, seeds: Span_const_tuple_WasmOpcode_Float32) {
        let domains: *const Domain_tuple_WasmOpcode_Float32 =
            RegistrationWithDomainsBase_WasmOpcode_Float32::GetDomains(
                this as *const RegistrationWithDomainsBase_WasmOpcode_Float32,
            );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_CopyableAny);
            Domain_tuple_WasmOpcode_Float32::FromValue(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_CopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    string_view { __data_: c"Could not turn value into corpus type".as_ptr(), __size_: 37 },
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
            Domain_tuple_WasmOpcode_Float32::ValidateCorpusValue(
                &raw mut status,
                domains,
                optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back(
                &raw mut (*this).base.seeds_,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
            );
        }
        Self::ctor(ret, this);
    }
}

impl Registration_3a70 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Registration_93e9, this: *mut Self, seeds: Span_53df) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_Float32_Float32);
            rt::temp!(t_3, RegistrationWithSeedsBase_37f5);
            rt::temp!(t_1, Registration_93e9);
            Registration_93e9::ctor_BasicTestInfo(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase_37f5::ctor_RegistrationWithDomainsBase_WasmOpcode_Float32_Float32(
                        t_3.p(),
                        {
                            RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor(
                                t_4.p(),
                                this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
                            );
                            t_4.live()
                        },
                    );
                    t_3.live()
                },
            );
            Registration_93e9::WithSeeds(ret, t_1.live(), seeds);
        }
    }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Self, this: *mut Self, seeds: Span_53df) {
        let domains: *const Domain_tuple_WasmOpcode_Float32_Float32 =
            RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::GetDomains(
                this as *const RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
            );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_CopyableAny);
            Domain_tuple_WasmOpcode_Float32_Float32::FromValue(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_CopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    string_view { __data_: c"Could not turn value into corpus type".as_ptr(), __size_: 37 },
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
            Domain_tuple_WasmOpcode_Float32_Float32::ValidateCorpusValue(
                &raw mut status,
                domains,
                optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back(
                &raw mut (*this).base.seeds_,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
            );
        }
        Self::ctor(ret, this);
    }
}

impl Registration_2465 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Registration_230c, this: *mut Self, seeds: Span_ece5) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_dd45);
            rt::temp!(t_3, RegistrationWithSeedsBase_16a1);
            rt::temp!(t_1, Registration_230c);
            Registration_230c::ctor_BasicTestInfo(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase_16a1::ctor_RegistrationWithDomainsBase_WasmOpcode_dd45(t_3.p(), {
                        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor(
                            t_4.p(),
                            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
                        );
                        t_4.live()
                    });
                    t_3.live()
                },
            );
            Registration_230c::WithSeeds(ret, t_1.live(), seeds);
        }
    }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Self, this: *mut Self, seeds: Span_ece5) {
        let domains: *const Domain_e303 = RegistrationWithDomainsBase_WasmOpcode_dd45::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_dd45,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_CopyableAny);
            Domain_e303::FromValue(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_CopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    string_view { __data_: c"Could not turn value into corpus type".as_ptr(), __size_: 37 },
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
            Domain_e303::ValidateCorpusValue(
                &raw mut status,
                domains,
                optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back(
                &raw mut (*this).base.seeds_,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
            );
        }
        Self::ctor(ret, this);
    }
}

impl Registration_b262 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Registration_c06f, this: *mut Self, seeds: Span_29dd) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_WasmOpcode_4194);
            rt::temp!(t_3, RegistrationWithSeedsBase_6c44);
            rt::temp!(t_1, Registration_c06f);
            Registration_c06f::ctor_BasicTestInfo(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase_6c44::ctor_RegistrationWithDomainsBase_WasmOpcode_4194(t_3.p(), {
                        RegistrationWithDomainsBase_WasmOpcode_4194::ctor(
                            t_4.p(),
                            this as *mut RegistrationWithDomainsBase_WasmOpcode_4194,
                        );
                        t_4.live()
                    });
                    t_3.live()
                },
            );
            Registration_c06f::WithSeeds(ret, t_1.live(), seeds);
        }
    }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Self, this: *mut Self, seeds: Span_29dd) {
        let domains: *const Domain_38bd = RegistrationWithDomainsBase_WasmOpcode_4194::GetDomains(
            this as *const RegistrationWithDomainsBase_WasmOpcode_4194,
        );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_CopyableAny);
            Domain_38bd::FromValue(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_CopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    string_view { __data_: c"Could not turn value into corpus type".as_ptr(), __size_: 37 },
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
            Domain_38bd::ValidateCorpusValue(
                &raw mut status,
                domains,
                optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back(
                &raw mut (*this).base.seeds_,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
            );
        }
        Self::ctor(ret, this);
    }
}

impl Registration_338b {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Registration_06c6, this: *mut Self, seeds: Span_14a1) {
        {
            rt::temp!(t_2, BasicTestInfo);
            rt::temp!(t_4, RegistrationWithDomainsBase_i32_i32_vector_u8_bool);
            rt::temp!(t_3, RegistrationWithSeedsBase_3f8a);
            rt::temp!(t_1, Registration_06c6);
            Registration_06c6::ctor_BasicTestInfo(
                t_1.p(),
                {
                    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), &raw mut (*this).test_info_);
                    t_2.live()
                },
                (*this).target_function_,
                {
                    RegistrationWithSeedsBase_3f8a::ctor_RegistrationWithDomainsBase_i32_i32_vector_u8_bool(t_3.p(), {
                        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor(
                            t_4.p(),
                            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
                        );
                        t_4.live()
                    });
                    t_3.live()
                },
            );
            Registration_06c6::WithSeeds(ret, t_1.live(), seeds);
        }
    }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn WithSeeds(ret: *mut Self, this: *mut Self, seeds: Span_14a1) {
        let domains: *const Domain_tuple_i32_i32_vector_u8_bool =
            RegistrationWithDomainsBase_i32_i32_vector_u8_bool::GetDomains(
                this as *const RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            );
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_CopyableAny);
            Domain_tuple_i32_i32_vector_u8_bool::FromValue(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_CopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                InvalidArgumentError(
                    &raw mut status,
                    string_view { __data_: c"Could not turn value into corpus type".as_ptr(), __size_: 37 },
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
            Domain_tuple_i32_i32_vector_u8_bool::ValidateCorpusValue(
                &raw mut status,
                domains,
                optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
            );
            let _status_2 = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                Self::ReportBadSeed(this, seed, &raw const status);
                continue;
            }
            vector_CopyableAny::push_back(
                &raw mut (*this).base.seeds_,
                optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
            );
        }
        Self::ctor(ret, this);
    }
}

impl Registration_NoFixture_fn_61b4 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_NoFixture_fn_d06d {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_NoFixture_fn_204e {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_JSONTest_member_1aff {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_168e {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_181a {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_a721 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_a9a6 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_f95d {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_8f4b {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_2ba0 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_3564 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_53ff {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_78b3 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) { *ret = vector_CopyableAny::new(); }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector_CopyableAny, this: *const Self) {
        vector_CopyableAny::ctor(ret, &raw const (*this).base.seeds_);
    }
}

impl Registration_NoFixture_fn_61b4 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_NoFixture_fn_d06d {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_NoFixture_fn_204e {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_JSONTest_member_1aff {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_168e {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_181a {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_a721 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_a9a6 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_f95d {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_8f4b {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_2ba0 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_3564 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_c06f {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_53ff {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_78b3 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl Registration_NoFixture_fn_61b4 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*const string, *const string)>,
        base: *mut RegistrationWithDomainsBase_string_string,
    ) {
        RegistrationWithDomainsBase_string_string::ctor(this as *mut RegistrationWithDomainsBase_string_string, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_NoFixture_fn_204e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: Option<unsafe fn(*mut vector_i32, i32)>,
        base: *mut RegistrationWithDomainsBase_vector_i32_i32,
    ) {
        RegistrationWithDomainsBase_vector_i32_i32::ctor(this as *mut RegistrationWithDomainsBase_vector_i32_i32, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_JSONTest_member_1aff {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_string,
    ) {
        RegistrationWithDomainsBase_string::ctor(this as *mut RegistrationWithDomainsBase_string, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_168e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_ModuleGraphSpec,
    ) {
        RegistrationWithDomainsBase_ModuleGraphSpec::ctor(
            this as *mut RegistrationWithDomainsBase_ModuleGraphSpec,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_181a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_string_Flags_vector_u8,
    ) {
        RegistrationWithDomainsBase_string_Flags_vector_u8::ctor(
            this as *mut RegistrationWithDomainsBase_string_Flags_vector_u8,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_a721 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_string_Flags_vector_u16,
    ) {
        RegistrationWithDomainsBase_string_Flags_vector_u16::ctor(
            this as *mut RegistrationWithDomainsBase_string_Flags_vector_u16,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_a9a6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_set_i32_set_i32,
    ) {
        RegistrationWithDomainsBase_set_i32_set_i32::ctor(
            this as *mut RegistrationWithDomainsBase_set_i32_set_i32,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_f95d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_i32,
    ) {
        RegistrationWithDomainsBase_i32::ctor(this as *mut RegistrationWithDomainsBase_i32, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_97c5 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_236f {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase_1e2f,
    ) {
        RegistrationWithSeedsBase_1e2f::ctor(this as *mut RegistrationWithSeedsBase_1e2f, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_3a70 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_Float32_Float32::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_Float32_Float32,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_93e9 {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase_37f5,
    ) {
        RegistrationWithSeedsBase_37f5::ctor(this as *mut RegistrationWithSeedsBase_37f5, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_8f4b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1,
    ) {
        RegistrationWithDomainsBase_array_Simd128_4_dfa1::ctor(
            this as *mut RegistrationWithDomainsBase_array_Simd128_4_dfa1,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_2465 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
    ) {
        RegistrationWithDomainsBase_WasmOpcode_dd45::ctor(
            this as *mut RegistrationWithDomainsBase_WasmOpcode_dd45,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_230c {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase_16a1,
    ) {
        RegistrationWithSeedsBase_16a1::ctor(this as *mut RegistrationWithSeedsBase_16a1, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_2ba0 {
    #[inline]
    pub unsafe fn ctor(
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

impl Registration_3564 {
    #[inline]
    pub unsafe fn ctor(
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

impl Registration_b262 {
    #[inline]
    pub unsafe fn ctor(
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

impl Registration_c06f {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase_6c44,
    ) {
        RegistrationWithSeedsBase_6c44::ctor(this as *mut RegistrationWithSeedsBase_6c44, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_53ff {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_vector_Module,
    ) {
        RegistrationWithDomainsBase_vector_Module::ctor(this as *mut RegistrationWithDomainsBase_vector_Module, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_78b3 {
    #[inline]
    pub unsafe fn ctor(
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

impl Registration_338b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
    ) {
        RegistrationWithDomainsBase_i32_i32_vector_u8_bool::ctor(
            this as *mut RegistrationWithDomainsBase_i32_i32_vector_u8_bool,
            base,
        );
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

impl Registration_06c6 {
    #[inline]
    pub unsafe fn ctor_BasicTestInfo(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: rt::MemberFn,
        base: *mut RegistrationWithSeedsBase_3f8a,
    ) {
        RegistrationWithSeedsBase_3f8a::ctor(this as *mut RegistrationWithSeedsBase_3f8a, base);
        BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(&raw mut (*this).test_info_, info);
        (*this).target_function_ = target_function;
    }
}

// Returns a registration for a fuzz test based on `Fixture` and
// `target_function`. `target_function` must be a pointer to a member function
// of `Fixture` or its base class.
//
// This is an advanced API; in almost all cases you should prefer registring
// your fixture-based fuzz tests with the FUZZ_TEST_F macro. Unlike the macro,
// this function allows customizing `suite_name`, `test_name`, `file`, and
// `line`. For example, it is suitable when you want to register fuzz tests with
// dynamically generated test names.
//
// Note: If `Fixture` is a GoogleTest fixture, make sure that all fuzz tests
// registered with `suite_name` also use `Fixture`. Otherwise, you may encounter
// undefined behavior when it comes to test suite setup and teardown.
pub unsafe fn GetRegistrationWithFixture_JSONTest_member(
    ret: *mut Registration_JSONTest_member_0a94,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_JSONTest_member_0a94::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_ModuleGraphFuzzTest_member(
    ret: *mut Registration_bda9,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_bda9::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_RegExpOneByteTest_member(
    ret: *mut Registration_8b3c,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_8b3c::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_RegExpTwoByteTest_member(
    ret: *mut Registration_e905,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_e905::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_SafepointTableFuzzTest_member(
    ret: *mut Registration_5488,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_5488::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_0302(
    ret: *mut Registration_ec22,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_ec22::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_6c25(
    ret: *mut Registration_b0f0,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_b0f0::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_d5a1(
    ret: *mut Registration_be76,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_be76::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_41bd(
    ret: *mut Registration_e44f,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_e44f::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_eed8(
    ret: *mut Registration_45ce,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_45ce::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_bd8c(
    ret: *mut Registration_c0f4,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_c0f4::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_d680(
    ret: *mut Registration_14c9,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_14c9::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_6cbb(
    ret: *mut Registration_7916,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_7916::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn GetRegistrationWithFixture_TypeCanonicalizerTest_member(
    ret: *mut Registration_a3a5,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_a3a5::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn fuzztest_GetRegistrationWithFixture_ModuleGenerationTest_member_string_string_string_i32_member_317_15e22(
    ret: *mut Registration_040b,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_040b::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn fuzztest_GetRegistrationWithFixture_ModuleGenerationTest_member_string_string_string_i32_member_317_e4e36(
    ret: *mut Registration_5795,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = true;
        Registration_5795::ctor(ret, t_1.live(), target_function);
    }
}

// Returns a registration for a fuzz test based on `target_function`, which
// should be a function pointer.
//
// This is an advanced API; in almost all cases you should prefer registring
// your fuzz tests with the FUZZ_TEST macro. Unlike the macro, this function
// allows customizing `suite_name`, `test_name`, `file`, and `line`. For
// example, it is suitable when you want to register fuzz tests with dynamically
// generated test names.
pub unsafe fn fuzztest_GetRegistration_fn_string_string_string_i32_fn_336_3a6ed(
    ret: *mut Registration_NoFixture_fn_fcce,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: Option<unsafe fn(*const string, *const string)>,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = false;
        Registration_NoFixture_fn_fcce::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn fuzztest_GetRegistration_fn_string_string_string_i32_fn_336_dd2bc(
    ret: *mut Registration_NoFixture_fn_d06d,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: Option<unsafe fn(*mut string)>,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = false;
        Registration_NoFixture_fn_d06d::ctor(ret, t_1.live(), target_function);
    }
}

pub unsafe fn fuzztest_GetRegistration_fn_string_string_string_i32_fn_336_c7916(
    ret: *mut Registration_NoFixture_fn_3dd7,
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: Option<unsafe fn(*mut vector_i32, i32)>,
) {
    {
        rt::temp!(t_1, BasicTestInfo);
        let v_2 = t_1.p();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).suite_name, suite_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).test_name, test_name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).file, file);
        (*v_2).line = line;
        (*v_2).uses_fixture = false;
        Registration_NoFixture_fn_3dd7::ctor(ret, t_1.live(), target_function);
    }
}
