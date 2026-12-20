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
// From third_party/fuzztest/src/fuzztest/internal/printer.h

use crate::experimental::fuzztests::modules_fuzztest::DefaultExportKind;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_DictionaryEntry_string};
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, __Cr_vector_Value_e452e, __Cr_vector_a38e9, vector_BigO, vector_FuzzExtMulPairwiseTree,
    vector_JsType, vector_Nullability, vector_ValueType, vector_i32, vector_i8, vector_u16, vector_vector_u16,
    vector_vector_u8,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny_7dda, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny, tuple_string_string,
    tuple_vector_i32_i32,
};
use crate::lib::variant::{
    __Cr_variant_38731, __union_0_0_ElementOfImplCorpusType_i32, variant_00fe, variant_37e9, variant_CopyableAny_dc04,
    variant_CopyableAny_f486, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_GenericKind, ElementOfImpl_OpKind,
    ElementOfImpl_SyntheticModuleKind, ElementOfImpl_ThenSettleKind, ElementOfImpl_WasmOpcode,
    ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryFlags_Lambda_54;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimd_Lambda_651, FuzzExtMulPairwiseTree,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder_IndirectDomain_Value, DomainBuilder_OwningDomain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_22b7,
    AggregateOfImpl_501d, AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a,
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe,
    AggregateOfImpl_FieldType_1_661c, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_Module_1_7774, AggregateOfImpl_NumType_1_7ad2, AggregateOfImpl_RecursionGroup_1_5817,
    AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e, AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ThenExportSpec_1_e32b, AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_u8_16_0_89f1, AggregateOfImpl_c116, AggregateOfImpl_daa3,
    AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ContainerOfImplBase, ContainerOfImplBase_0466, ContainerOfImplBase_128c, ContainerOfImplBase_1da4,
    ContainerOfImplBase_2a4c, ContainerOfImplBase_3040, ContainerOfImplBase_3ae1, ContainerOfImplBase_4c38,
    ContainerOfImplBase_72c1, ContainerOfImplBase_7eda, ContainerOfImplBase_7ef9, ContainerOfImplBase_806d,
    ContainerOfImplBase_89a0, ContainerOfImplBase_911b, ContainerOfImplBase_9389, ContainerOfImplBase_c3e7,
    ContainerOfImplBase_d4a7, ContainerOfImplBase_db18, ContainerOfImplBase_eb73, SequenceContainerOfImpl,
    SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2,
    SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    SequenceContainerOfImpl_vector_FieldType_ad7d, SequenceContainerOfImpl_vector_Module_Domain_Module,
    SequenceContainerOfImpl_vector_StmtSpec_3667, SequenceContainerOfImpl_vector_SubType_db79,
    SequenceContainerOfImpl_vector_ValType_dc8a, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16, SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77, SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_8317, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_1128, DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64,
    DomainBase_ArbitraryImpl_i32_i32, DomainBase_ArbitraryImpl_i8_i8, DomainBase_ArbitraryImpl_u16_u16,
    DomainBase_ArbitraryImpl_u32_u32, DomainBase_ArbitraryImpl_u8_u8, DomainBase_InRangeImpl_i32_i32,
    DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32, DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_06ff, MapImpl_Lambda_1679, MapImpl_Lambda_3383, MapImpl_Lambda_3ac6, MapImpl_Lambda_4042,
    MapImpl_Lambda_5faa, MapImpl_Lambda_8872, MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64,
    MapImpl_Lambda_ArbitraryImpl_string, MapImpl_Lambda_InRangeImpl_i32, MapImpl_Lambda_e246, MapImpl_Lambda_e38c,
    MapImpl_fn_9d1d, MapImpl_fn_Domain_Value, MapImpl_fn_fb3d, ReversibleMapImpl_Lambda_Lambda_6b8c,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32, internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2538, OneOfImpl_2674, OneOfImpl_8399, OneOfImpl_9a48, OneOfImpl_9ab7, OneOfImpl_9f26,
    OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    OneOfImpl_a0e3, OneOfImpl_bebd,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImpl_53a7, VariantOfImpl_8c94, VariantOfImpl_fd79,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_0c9f, AggregatePrinter_0f92, AggregatePrinter_14a4, AggregatePrinter_166f, AggregatePrinter_19d5,
    AggregatePrinter_22ca, AggregatePrinter_2943, AggregatePrinter_2f23, AggregatePrinter_2f53, AggregatePrinter_3236,
    AggregatePrinter_3863, AggregatePrinter_4064, AggregatePrinter_4957, AggregatePrinter_4cc5, AggregatePrinter_4fe4,
    AggregatePrinter_59c2, AggregatePrinter_5e45, AggregatePrinter_6002, AggregatePrinter_69c2, AggregatePrinter_70d8,
    AggregatePrinter_8164, AggregatePrinter_9136, AggregatePrinter_9d32, AggregatePrinter_9fb8, AggregatePrinter_a05a,
    AggregatePrinter_d1b5, AggregatePrinter_d3af, AggregatePrinter_da80, AggregatePrinter_f425, AggregatePrinter_fd57,
    AggregatePrinter_fe15, AutodetectAggregatePrinter, ContainerPrinter, ContainerPrinter_66ba, ContainerPrinter_c091,
    ContainerPrinter_e6b8, FloatingPrinter, IntegralPrinter, MappedPrinter_Lambda_1552, MappedPrinter_Lambda_4ce7,
    MappedPrinter_Lambda_6af3, MappedPrinter_Lambda_82ab, MappedPrinter_Lambda_83de, MappedPrinter_Lambda_8b28,
    MappedPrinter_Lambda_9663, MappedPrinter_Lambda_ArbitraryImpl_bool, MappedPrinter_Lambda_ArbitraryImpl_f64,
    MappedPrinter_Lambda_ArbitraryImpl_string, MappedPrinter_Lambda_ArbitraryImpl_u32,
    MappedPrinter_Lambda_InRangeImpl_i32, MappedPrinter_Lambda_c74d, MappedPrinter_fn_Domain_Value,
    MappedPrinter_fn_b300, MappedPrinter_fn_e17f, UnknownPrinter, VariantPrinter_13de, VariantPrinter_1b4b,
    VariantPrinter_250b, VariantPrinter_456d, VariantPrinter_70a0, VariantPrinter_Domain_Value_ad88,
    VariantPrinter_Domain_Value_c3ea, VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8, VariantPrinter_a002,
    VariantPrinter_b0fb, VariantPrinter_c13d, VariantPrinter_e039, VariantPrinter_f640, VariantPrinter_fecb,
    internal_AggregatePrinter_93c9b, internal_MappedPrinter_895f1, internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec,
    internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf,
};

/// The mode that determines how a domain printer's formatting function should
/// format the value.
pub type PrintMode = i32;
pub mod print_mode {
    /// The value should be formatted as human-readable.
    pub const kHumanReadable: i32 = 0;
    /// The value should be formatted as valid source code, e.g., to appear in a
    /// reproducer test.
    pub const kSourceCode: i32 = 1;
}

/// Invokes PrintCorpusValue or PrintUserValue from the domain's type printer,
/// depending on what's available. It will automatically call GetValue if needed
/// for the PrintUserValue call.
pub unsafe fn domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_d1903<T: Copy>(
    domain: *const Domain<T>,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain::<T>::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_IndirectDomain_Value(
    domain: *const DomainBuilder_IndirectDomain_Value,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = DomainBuilder_IndirectDomain_Value::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_OwningDomain_Value(
    domain: *const DomainBuilder_OwningDomain_Value,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = DomainBuilder_OwningDomain_Value::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1277(
    domain: *const AggregateOfImpl_array_i32_4_0_8b08,
    corpus_value: *const __Cr_array_b7f31<i32, 4>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_i32_4_0_8b08::internal_GetPrinter_const_4612f(domain);
    AggregatePrinter_166f::PrintCorpusValue_array_i32_4_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4ae1(
    domain: *const AggregateOfImpl_array_u8_16_0_89f1,
    corpus_value: *const __Cr_array_b7f31<u8, 16>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_u8_16_0_89f1::GetPrinter(domain);
    AggregatePrinter_fd57::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_98cb(
    domain: *const AggregateOfImpl_array_Simd128_2_fa4c,
    corpus_value: *const __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_2_fa4c::internal_GetPrinter_const_69064(domain);
    AggregatePrinter_22ca::PrintCorpusValue_tuple_CopyableAny_CopyableAny_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_0881(
    domain: *const AggregateOfImpl_array_Simd128_3_fe02,
    corpus_value: *const tuple_CopyableAny_aefe,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_3_fe02::internal_GetPrinter_const_7e938(domain);
    AggregatePrinter_a05a::PrintCorpusValue_tuple_CopyableAny_aefe_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d381(
    domain: *const AggregateOfImpl_array_Simd128_4_f915,
    corpus_value: *const tuple_CopyableAny_7dda,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_4_f915::internal_GetPrinter_const_bbd98(domain);
    AggregatePrinter_da80::PrintCorpusValue_tuple_CopyableAny_7dda_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1bbc(
    domain: *const AggregateOfImpl_22b7,
    corpus_value: *const tuple_string_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_22b7::internal_GetPrinter_const_d6a1d(domain);
    AggregatePrinter_5e45::PrintCorpusValue_tuple_string_CopyableAny_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_8dd8(
    domain: *const AggregateOfImpl_a415,
    corpus_value: *const tuple_i32_i32_vector_u8_bool,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_a415::internal_GetPrinter_const_e39fd(domain);
    AggregatePrinter_14a4::PrintCorpusValue_tuple_i32_i32_vector_u8_bool_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_97c6(
    domain: *const AggregateOfImpl_daa3,
    corpus_value: *const tuple_i32_i32_vector_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_daa3::internal_GetPrinter_const_a88b7(domain);
    AggregatePrinter_0f92::PrintCorpusValue_tuple_i32_i32_vector_u8_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2d5d(
    domain: *const AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    corpus_value: *const __Cr_tuple_39ed7<i32>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_i32_0_InRangeImpl_i32::internal_GetPrinter_const_75c7b(domain);
    AggregatePrinter_d3af::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e18a(
    domain: *const AggregateOfImpl_0eec,
    corpus_value: *const tuple_8356,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0eec::internal_GetPrinter_const_718b2(domain);
    AggregatePrinter_4fe4::PrintCorpusValue_tuple_8356_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2b08(
    domain: *const AggregateOfImpl_0700,
    corpus_value: *const tuple_list_i32_list_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0700::internal_GetPrinter_const_92099(domain);
    AggregatePrinter_4957::PrintCorpusValue_tuple_list_i32_list_i32_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_5baa(
    domain: *const AggregateOfImpl_ef16,
    corpus_value: *const tuple_string_string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ef16::internal_GetPrinter_const_6a194(domain);
    AggregatePrinter_69c2::PrintCorpusValue_tuple_string_string_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_15a5(
    domain: *const AggregateOfImpl_fd18,
    corpus_value: *const tuple_ASTNode_CopyableAny_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_fd18::internal_GetPrinter_const_3f0ff(domain);
    AggregatePrinter_2f23::internal_PrintCorpusValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_783e1(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_92aa(
    domain: *const AggregateOfImpl_6a30,
    corpus_value: *const tuple_ASTNode_CopyableAny_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_6a30::internal_GetPrinter_const_ba939(domain);
    AggregatePrinter_3236::internal_PrintCorpusValue_tuple_ASTNode_CopyableAny_CopyableAny_ref_Forma_1f04b(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_1cbd(
    domain: *const AggregateOfImpl_tuple_string_0_cf4a,
    corpus_value: *const __Cr_tuple_39ed7<string>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_string_0_cf4a::internal_GetPrinter_const_6f4a7(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_tuple_string_0_cf4a, ArbitraryImpl_string>::PrintCorpusValue_tuple_string_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_9e68(
    domain: *const AggregateOfImpl_tuple_string_0_4be0,
    corpus_value: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_string_0_4be0::internal_GetPrinter_const_6f4a7(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_tuple_string_0_4be0, MapImpl_fn_Domain_Value>::PrintCorpusValue_tuple_tuple_CopyableAny_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b808(
    domain: *const AggregateOfImpl_85b5,
    corpus_value: *const tuple_vector_i32_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_85b5::internal_GetPrinter_const_22b94(domain);
    AggregatePrinter_70d8::PrintCorpusValue_tuple_vector_i32_i32_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_f024(
    domain: *const AggregateOfImpl_0512,
    corpus_value: *const __Cr_tuple_39ed7<list_CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0512::internal_GetPrinter_const_d1023(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_0512, SequenceContainerOfImpl_vector_Module_Domain_Module>::PrintCorpusValue_tuple_list_CopyableAny_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_57ab(
    domain: *const AggregateOfImpl_c116,
    corpus_value: *const __Cr_tuple_39ed7<tuple_fff1>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_c116::internal_GetPrinter_const_ca407(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_c116, AggregateOfImpl_ModuleGraphSpec_b23a>::PrintCorpusValue_tuple_59d1_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_0a26(
    domain: *const AggregateOfImpl_a0e1,
    corpus_value: *const tuple_292b,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_a0e1::internal_GetPrinter_const_eccd8(domain);
    AggregatePrinter_d1b5::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_86b0(
    domain: *const AggregateOfImpl_fdc7,
    corpus_value: *const tuple_b38f,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_fdc7::internal_GetPrinter_const_75b47(domain);
    AggregatePrinter_59c2::PrintCorpusValue_tuple_b38f_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3ddc(
    domain: *const AggregateOfImpl_501d,
    corpus_value: *const tuple_1705,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_501d::internal_GetPrinter_const_3883c(domain);
    AggregatePrinter_0c9f::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1956(
    domain: *const AggregateOfImpl_860a,
    corpus_value: *const tuple_c20e,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_860a::internal_GetPrinter_const_f9ec1(domain);
    AggregatePrinter_9136::PrintCorpusValue_tuple_c20e_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b7bd(
    domain: *const AggregateOfImpl_aa58,
    corpus_value: *const tuple_8723,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_aa58::GetPrinter(domain);
    AggregatePrinter_4064::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_137f(
    domain: *const AggregateOfImpl_0be6,
    corpus_value: *const tuple_5abf,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0be6::GetPrinter(domain);
    AggregatePrinter_9d32::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_46a0(
    domain: *const AggregateOfImpl_DriverActionSpec_3f17,
    corpus_value: *const tuple_ElementOfImplCorpusType_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_DriverActionSpec_3f17::internal_GetPrinter_const_ee8c1(domain);
    AggregatePrinter_3863::PrintCorpusValue_tuple_ElementOfImplCorpusType_u8_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_74c8(
    domain: *const AggregateOfImpl_EdgeSpec_1_4dbe,
    corpus_value: *const __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_EdgeSpec_1_4dbe::internal_GetPrinter_const_abbc0(domain);
    AggregatePrinter_fe15::PrintCorpusValue_tuple_u8_ElementOfImplCorpusType_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_fafb(
    domain: *const AggregateOfImpl_ModuleGraphSpec_b23a,
    corpus_value: *const tuple_fff1,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ModuleGraphSpec_b23a::internal_GetPrinter_const_3923a(domain);
    AggregatePrinter_9fb8::PrintCorpusValue_tuple_fff1_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_27aa(
    domain: *const AggregateOfImpl_SourceModuleSpec_d111,
    corpus_value: *const tuple_5bd2,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_SourceModuleSpec_d111::GetPrinter(domain);
    AggregatePrinter_f425::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_0945(
    domain: *const AggregateOfImpl_StmtSpec_1_041e,
    corpus_value: *const tuple_59c5,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_StmtSpec_1_041e::internal_GetPrinter_const_ebbe2(domain);
    AggregatePrinter_4cc5::PrintCorpusValue_tuple_59c5_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d939(
    domain: *const AggregateOfImpl_ThenExportSpec_1_e32b,
    corpus_value: *const tuple_225c,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ThenExportSpec_1_e32b::internal_GetPrinter_const_6fbcf(domain);
    AggregatePrinter_19d5::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b206(
    domain: *const AggregateOfImpl_ArrayType_1_e6c3,
    corpus_value: *const __Cr_tuple_39ed7<tuple_f893>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ArrayType_1_e6c3::internal_GetPrinter_const_73c5c(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c>::PrintCorpusValue_tuple_07ea_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2363(
    domain: *const AggregateOfImpl_FieldType_1_661c,
    corpus_value: *const tuple_f893,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_FieldType_1_661c::internal_GetPrinter_const_df2a3(domain);
    AggregatePrinter_2943::PrintCorpusValue_tuple_f893_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_190b(
    domain: *const AggregateOfImpl_FunctionType_1_8b68,
    corpus_value: *const tuple_4b37,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_FunctionType_1_8b68::internal_GetPrinter_const_133d1(domain);
    AggregatePrinter_6002::PrintCorpusValue_tuple_4b37_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e1e9(
    domain: *const AggregateOfImpl_Module_1_7774,
    corpus_value: *const __Cr_tuple_39ed7<list_24c3>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_Module_1_7774::internal_GetPrinter_const_d852d(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_Module_1_7774, SequenceContainerOfImpl_6df2>::PrintCorpusValue_tuple_44cc_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_9354(
    domain: *const AggregateOfImpl_NumType_1_7ad2,
    corpus_value: *const __Cr_tuple_39ed7<usize>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_NumType_1_7ad2::internal_GetPrinter_const_acfe4(domain);
    AggregatePrinter_8164::PrintCorpusValue_tuple_ElementOfImplCorpusType_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_5819(
    domain: *const AggregateOfImpl_RecursionGroup_1_5817,
    corpus_value: *const tuple_7018,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_RecursionGroup_1_5817::internal_GetPrinter_const_9b627(domain);
    AggregatePrinter_2f53::PrintCorpusValue_tuple_7018_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3bc0(
    domain: *const AggregateOfImpl_StructType_1_323a,
    corpus_value: *const __Cr_tuple_39ed7<list_c801>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_StructType_1_323a::internal_GetPrinter_const_c2fd3(domain);
    internal_AggregatePrinter_93c9b::<AggregateOfImpl_StructType_1_323a, SequenceContainerOfImpl_vector_FieldType_ad7d>::PrintCorpusValue_tuple_a178_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_ArbitraryImpl_bool(
    domain: *const ArbitraryImpl_bool,
    corpus_value: bool,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_bool::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_bool(
        &raw const printer,
        DomainBase_ArbitraryImpl_bool_bool::GetValue(domain as *const DomainBase_ArbitraryImpl_bool_bool, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_i8(
    domain: *const ArbitraryImpl<i8>,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl::<i8>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue(
        &raw const printer,
        DomainBase_ArbitraryImpl_i8_i8::GetValue(domain as *const DomainBase_ArbitraryImpl_i8_i8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_f64(
    domain: *const ArbitraryImpl_f64,
    corpus_value: f64,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_f64::GetPrinter(domain);
    FloatingPrinter::PrintUserValue_f64(
        &raw const printer,
        DomainBase_ArbitraryImpl_f64_f64::GetValue(domain as *const DomainBase_ArbitraryImpl_f64_f64, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_i32(
    domain: *const ArbitraryImpl<i32>,
    corpus_value: i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl::<i32>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        DomainBase_ArbitraryImpl_i32_i32::GetValue(domain as *const DomainBase_ArbitraryImpl_i32_i32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: *const string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<string, T, string, ContainerDictionary<string>, optional_DictionaryEntry_string>,
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_DictionaryEntry_string,
    >::internal_GetPrinter_const_99025(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<
                    string,
                    T,
                    string,
                    ContainerDictionary<string>,
                    optional_DictionaryEntry_string,
                >,
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional_DictionaryEntry_string,
            >,
    );
    {
        rt::temp!(t_1, string);
        ContainerOfImplBase::<
            SequenceContainerOfImpl<string, T, string, ContainerDictionary<string>, optional_DictionaryEntry_string>,
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_DictionaryEntry_string,
        >::GetValue_string_ref(
            t_1.p(),
            domain
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        string,
                        T,
                        string,
                        ContainerDictionary<string>,
                        optional_DictionaryEntry_string,
                    >,
                    string,
                    T,
                    string,
                    ContainerDictionary<string>,
                    optional_DictionaryEntry_string,
                >,
            corpus_value,
        );
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ArbitraryImpl_u8(
    domain: *const ArbitraryImpl<u8>,
    corpus_value: u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl::<u8>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u8(
        &raw const printer,
        DomainBase_ArbitraryImpl_u8_u8::GetValue(domain as *const DomainBase_ArbitraryImpl_u8_u8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_u32(
    domain: *const ArbitraryImpl<u32>,
    corpus_value: u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl::<u32>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        DomainBase_ArbitraryImpl_u32_u32::GetValue(domain as *const DomainBase_ArbitraryImpl_u32_u32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_u16(
    domain: *const ArbitraryImpl<u16>,
    corpus_value: u16,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl::<u16>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u16(
        &raw const printer,
        DomainBase_ArbitraryImpl_u16_u16::GetValue(domain as *const DomainBase_ArbitraryImpl_u16_u16, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ba5f(
    domain: *const AssociativeContainerOfImpl_map_string_Value_0029,
    corpus_value: *const list_tuple_string_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_7ef9::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_7ef9);
    ContainerPrinter::<AssociativeContainerOfImpl_map_string_Value_0029, AggregateOfImpl_22b7>::PrintCorpusValue_list_tuple_string_CopyableAny_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e06d(
    domain: *const AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    corpus_value: *const list_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_9389::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_9389);
    ContainerPrinter_66ba::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_BitFlagCombinationOfImpl_Flag(
    domain: *const BitFlagCombinationOfImpl_Flag,
    corpus_value: Flag,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = BitFlagCombinationOfImpl_Flag::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_Flag(
        &raw const printer,
        DomainBase_1128::GetValue(domain as *const DomainBase_1128, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_Value(
    domain: *const ElementOfImpl<Value, __Cr_vector_Value_e452e>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl::<Value, __Cr_vector_Value_e452e>::internal_GetPrinter_const_deb33(domain);
    {
        rt::temp!(t_1, Value);
        ElementOfImpl::<Value, __Cr_vector_Value_e452e>::internal_GetValue_ElementOfImplCorpusType_const_8e0af(
            t_1.p(),
            domain,
            corpus_value,
        );
        UnknownPrinter::PrintUserValue::<Value>(&raw mut printer, t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_bool(
    domain: *const ElementOfImpl<bool, vector_bool>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<bool, vector_bool>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue_bool(
        &raw const printer,
        ElementOfImpl::<bool, vector_bool>::internal_GetValue_ElementOfImplCorpusType_const_9a0a5(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_i8(
    domain: *const ElementOfImpl<i8, vector_i8>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<i8, vector_i8>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue(
        &raw const printer,
        ElementOfImpl::<i8, vector_i8>::internal_GetValue_ElementOfImplCorpusType_const_b261d(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_i32(
    domain: *const ElementOfImpl<i32, vector_i32>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<i32, vector_i32>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        ElementOfImpl::<i32, vector_i32>::internal_GetValue_ElementOfImplCorpusType_const_b261d(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_vector_u8(
    domain: *const ElementOfImpl<vector_JsType, vector_vector_u8>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<vector_JsType, vector_vector_u8>::internal_GetPrinter_const_b2067(domain);
    {
        rt::temp!(t_1, vector_JsType);
        ElementOfImpl::<vector_JsType, vector_vector_u8>::internal_GetValue_ElementOfImplCorpusType_const_2afcb(
            t_1.p(),
            domain,
            corpus_value,
        );
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_vector_u16(
    domain: *const ElementOfImpl<vector_u16, vector_vector_u16>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl::<vector_u16, vector_vector_u16>::internal_GetPrinter_const_deb33(domain);
    {
        rt::temp!(t_1, vector_u16);
        ElementOfImpl::<vector_u16, vector_vector_u16>::internal_GetValue_ElementOfImplCorpusType_const_2afcb(
            t_1.p(),
            domain,
            corpus_value,
        );
        UnknownPrinter::PrintUserValue::<vector_u16>(&raw mut printer, t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_u32(
    domain: *const ElementOfImpl<u32, vector_BigO>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<u32, vector_BigO>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        ElementOfImpl::<u32, vector_BigO>::internal_GetValue_ElementOfImplCorpusType_const_b261d(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_DefaultExportKind(
    domain: *const ElementOfImpl<DefaultExportKind, vector_JsType>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<DefaultExportKind, vector_JsType>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue_DefaultExportKind(
        &raw const printer,
        ElementOfImpl::<DefaultExportKind, vector_JsType>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_DriverActionKind(
    domain: *const ElementOfImpl_DriverActionKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_DriverActionKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_DriverActionKind(
        &raw const printer,
        ElementOfImpl_DriverActionKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_EdgeKind(
    domain: *const ElementOfImpl_EdgeKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_EdgeKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_EdgeKind(
        &raw const printer,
        ElementOfImpl_EdgeKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_OpKind(
    domain: *const ElementOfImpl_OpKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_OpKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_OpKind(
        &raw const printer,
        ElementOfImpl_OpKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_c3ec(
    domain: *const ElementOfImpl_SyntheticModuleKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_SyntheticModuleKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_SyntheticModuleKind(
        &raw const printer,
        ElementOfImpl_SyntheticModuleKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_ThenSettleKind(
    domain: *const ElementOfImpl_ThenSettleKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_ThenSettleKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_ThenSettleKind(
        &raw const printer,
        ElementOfImpl_ThenSettleKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_WrapperKind(
    domain: *const ElementOfImpl_WrapperKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_WrapperKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_WrapperKind(
        &raw const printer,
        ElementOfImpl_WrapperKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_SharedFlag(
    domain: *const ElementOfImpl_SharedFlag,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl_SharedFlag::internal_GetPrinter_const_deb33(domain);
    UnknownPrinter::PrintUserValue::<StrongAlias<SharedFlagTag, bool>>(
        &raw mut printer,
        &ElementOfImpl_SharedFlag::internal_GetValue_ElementOfImplCorpusType_const_b261d(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_b9b8(
    domain: *const ElementOfImpl<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer =
        ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::internal_GetPrinter_const_717d1(domain);
    AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(&raw mut printer, &ElementOfImpl::<FuzzExtMulPairwiseTree, vector_FuzzExtMulPairwiseTree>::internal_GetValue_ElementOfImplCorpusType_const_b261d(domain, corpus_value), out, mode);
}

pub unsafe fn PrintValue_ElementOfImpl_GenericKind(
    domain: *const ElementOfImpl_GenericKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_GenericKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_GenericKind(
        &raw const printer,
        ElementOfImpl_GenericKind::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_Nullability(
    domain: *const ElementOfImpl<Nullability, vector_Nullability>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::<Nullability, vector_Nullability>::internal_GetPrinter_const_42c09(domain);
    IntegralPrinter::PrintUserValue_Nullability(
        &raw const printer,
        ElementOfImpl::<Nullability, vector_Nullability>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_ValueType(
    domain: *const ElementOfImpl<ValueType, vector_ValueType>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl::<ValueType, vector_ValueType>::internal_GetPrinter_const_717d1(domain);
    AutodetectAggregatePrinter::PrintUserValue_ValueType(
        &raw mut printer,
        &ElementOfImpl::<ValueType, vector_ValueType>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_WasmOpcode(
    domain: *const ElementOfImpl_WasmOpcode,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_WasmOpcode::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_WasmOpcode(
        &raw const printer,
        ElementOfImpl_WasmOpcode::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn domain_implementor_PrintValue_T_CopyableAny_ref_FormatRawSink_PrintMode_45_4b0bf<T: Copy>(
    domain: *const FilterImpl<T>,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = FilterImpl::<T>::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_InRangeImpl_i8(
    domain: *const InRangeImpl<i8>,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl::<i8>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue(
        &raw const printer,
        DomainBase_InRangeImpl_i8_i8::GetValue(domain as *const DomainBase_InRangeImpl_i8_i8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_i32(
    domain: *const InRangeImpl<i32>,
    corpus_value: i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl::<i32>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        DomainBase_InRangeImpl_i32_i32::GetValue(domain as *const DomainBase_InRangeImpl_i32_i32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_u8(
    domain: *const InRangeImpl<u8>,
    corpus_value: u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl::<u8>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u8(
        &raw const printer,
        DomainBase_InRangeImpl_u8_u8::GetValue(domain as *const DomainBase_InRangeImpl_u8_u8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_u32(
    domain: *const InRangeImpl<u32>,
    corpus_value: u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl::<u32>::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        DomainBase_InRangeImpl_u32_u32::GetValue(domain as *const DomainBase_InRangeImpl_u32_u32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRegexpImpl(
    domain: *const InRegexpImpl,
    corpus_value: *const __Cr_vector_Edge_d92ad,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRegexpImpl::GetPrinter(domain);
    {
        rt::temp!(t_1, string);
        InRegexpImpl::GetValue(t_1.p(), domain, corpus_value);
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_2e49(
    domain: *const MapImpl_Lambda_ArbitraryImpl_bool,
    corpus_value: *const __Cr_tuple_39ed7<bool>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_ArbitraryImpl_bool::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_bool::PrintCorpusValue_tuple_bool(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_Lambda_ArbitraryImpl_f64(
    domain: *const MapImpl_Lambda_ArbitraryImpl_f64,
    corpus_value: *const __Cr_tuple_39ed7<f64>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_ArbitraryImpl_f64::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_f64::PrintCorpusValue_tuple_f64(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_bee8(
    domain: *const MapImpl_Lambda_ArbitraryImpl_string,
    corpus_value: *const __Cr_tuple_39ed7<string>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_ArbitraryImpl_string::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_string::PrintCorpusValue_tuple_string(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_0909(
    domain: *const MapImpl_Lambda_1679,
    corpus_value: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_1679::GetPrinter(domain);
    internal_MappedPrinter_895f1::<ArbitraryFlags_Lambda_54, OneOfImpl_9ab7>::PrintCorpusValue_tuple_variant_Flag_Flag(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__ad465(
    domain: *const internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    corpus_value: *const __Cr_tuple_39ed7<i8>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = internal_MapImpl_Lambda_InRangeImpl_i8_69b67::GetPrinter(domain);
    internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf::internal_PrintCorpusValue_tuple_i8_tuple_i8_ref_FormatRawSink_PrintMode_const_504_880d7(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f(
    domain: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    corpus_value: *const __Cr_tuple_39ed7<i8>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = internal_MapImpl_Lambda_InRangeImpl_i8_ff510::GetPrinter(domain);
    internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec::internal_PrintCorpusValue_tuple_i8_tuple_i8_ref_FormatRawSink_PrintMode_const_504_20e2a(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_0f65(
    domain: *const MapImpl_Lambda_06ff,
    corpus_value: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_06ff::GetPrinter(domain);
    MappedPrinter_Lambda_9663::PrintCorpusValue_25f3(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_214f(
    domain: *const MapImpl_Lambda_3ac6,
    corpus_value: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_3ac6::GetPrinter(domain);
    MappedPrinter_Lambda_c74d::PrintCorpusValue_24af(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_Lambda_InRangeImpl_i32(
    domain: *const MapImpl_Lambda_InRangeImpl_i32,
    corpus_value: *const __Cr_tuple_39ed7<i32>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_InRangeImpl_i32::GetPrinter(domain);
    MappedPrinter_Lambda_InRangeImpl_i32::PrintCorpusValue_tuple_i32(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_9b4a(
    domain: *const MapImpl_Lambda_e246,
    corpus_value: *const tuple_cefd,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_e246::GetPrinter(domain);
    MappedPrinter_Lambda_6af3::PrintCorpusValue_de7b(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_7941(
    domain: *const MapImpl_Lambda_e38c,
    corpus_value: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_e38c::GetPrinter(domain);
    MappedPrinter_Lambda_83de::PrintCorpusValue_5263(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_7a12(
    domain: *const MapImpl_Lambda_8872,
    corpus_value: *const tuple_i32_i32_tuple_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_8872::GetPrinter(domain);
    MappedPrinter_Lambda_8b28::PrintCorpusValue_tuple_i32_i32_tuple_i32(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3e57(
    domain: *const MapImpl_Lambda_3383,
    corpus_value: *const tuple_7caf,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_3383::GetPrinter(domain);
    MappedPrinter_Lambda_4ce7::PrintCorpusValue_ab1f(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4714(
    domain: *const MapImpl_Lambda_4042,
    corpus_value: *const tuple_d73d,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_4042::GetPrinter(domain);
    MappedPrinter_Lambda_1552::PrintCorpusValue_c6f4(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4044(
    domain: *const MapImpl_Lambda_5faa,
    corpus_value: *const __Cr_tuple_39ed7<variant_09ab>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_5faa::GetPrinter(domain);
    MappedPrinter_Lambda_82ab::PrintCorpusValue_6e1b(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4342(
    domain: *const MapImpl_fn_9d1d,
    corpus_value: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_fn_9d1d::GetPrinter(domain);
    MappedPrinter_fn_b300::PrintCorpusValue_6629(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b264(
    domain: *const MapImpl_fn_fb3d,
    corpus_value: *const __Cr_tuple_39ed7<list_CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_fn_fb3d::GetPrinter(domain);
    MappedPrinter_fn_e17f::PrintCorpusValue_tuple_list_CopyableAny(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_fn_Domain_Value(
    domain: *const MapImpl_fn_Domain_Value,
    corpus_value: *const __Cr_tuple_39ed7<CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_fn_Domain_Value::GetPrinter(domain);
    MappedPrinter_fn_Domain_Value::PrintCorpusValue_tuple_CopyableAny(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_5f88(
    domain: *const OneOfImpl_Domain_Value_566e,
    corpus_value: *const variant_CopyableAny_dc04,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_Domain_Value_566e::GetPrinter(domain);
    VariantPrinter_Domain_Value_c3ea::PrintCorpusValue_1196(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_124b(
    domain: *const OneOfImpl_Domain_Value_48b3,
    corpus_value: *const variant_CopyableAny_f486,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_Domain_Value_48b3::GetPrinter(domain);
    VariantPrinter_Domain_Value_ad88::PrintCorpusValue_aef4(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_921a(
    domain: *const OneOfImpl_8399,
    corpus_value: *const variant_37e9,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_8399::GetPrinter(domain);
    VariantPrinter_a002::PrintCorpusValue_245b(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_6e67(
    domain: *const OneOfImpl_9ab7,
    corpus_value: *const variant_ExitCodeT_SignalT,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_9ab7::GetPrinter(domain);
    VariantPrinter_250b::PrintCorpusValue_variant_Flag_Flag(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_95aa(
    domain: *const OneOfImpl_2538,
    corpus_value: *const __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_2538::GetPrinter(domain);
    VariantPrinter_e039::PrintCorpusValue_eba5(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d011(
    domain: *const OneOfImpl_9a48,
    corpus_value: *const variant_d3fa,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_9a48::GetPrinter(domain);
    VariantPrinter_c13d::PrintCorpusValue_7579(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_435d(
    domain: *const OneOfImpl_2674,
    corpus_value: *const variant_e1d0,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_2674::GetPrinter(domain);
    VariantPrinter_f640::PrintCorpusValue_eba5(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4e5a(
    domain: *const OneOfImpl_bebd,
    corpus_value: *const variant_ElementOfImplCorpusType_u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_bebd::GetPrinter(domain);
    VariantPrinter_13de::PrintCorpusValue_c4f9(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_6c93(
    domain: *const OneOfImpl_9f26,
    corpus_value: *const variant_ede0,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_9f26::GetPrinter(domain);
    VariantPrinter_1b4b::PrintCorpusValue_e0ae(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_461f(
    domain: *const OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    corpus_value: *const variant_i8_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::GetPrinter(domain);
    VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8::PrintCorpusValue_aa45(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_63d7(
    domain: *const OneOfImpl_a0e3,
    corpus_value: *const variant_1f78,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_a0e3::GetPrinter(domain);
    VariantPrinter_b0fb::PrintCorpusValue_3969(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_afbe(
    domain: *const ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
    corpus_value: *const __Cr_tuple_39ed7<u32>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_u32::PrintCorpusValue_tuple_u32(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b212(
    domain: *const ReversibleMapImpl_Lambda_Lambda_6b8c,
    corpus_value: *const tuple_array_i32_4,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImpl_Lambda_Lambda_6b8c::GetPrinter(domain);
    internal_MappedPrinter_895f1::<ArbitrarySimd_Lambda_651, AggregateOfImpl_array_i32_4_0_8b08>::PrintCorpusValue_tuple_array_i32_4(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_list_CopyableAny_ref<T: Copy>(
    domain: *const SequenceContainerOfImpl<
        __Cr_vector_a38e9<T, allocator<T>>,
        Domain<T>,
        list_CopyableAny,
        bool,
        __Cr_optional_15d95<bool>,
    >,
    corpus_value: *const list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            Domain<T>,
            list_CopyableAny,
            bool,
            __Cr_optional_15d95<bool>,
        >,
        __Cr_vector_a38e9<T, allocator<T>>,
        Domain<T>,
        list_CopyableAny,
        bool,
        __Cr_optional_15d95<bool>,
    >::internal_GetPrinter_const_951c7(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    Domain<T>,
                    list_CopyableAny,
                    bool,
                    __Cr_optional_15d95<bool>,
                >,
                __Cr_vector_a38e9<T, allocator<T>>,
                Domain<T>,
                list_CopyableAny,
                bool,
                __Cr_optional_15d95<bool>,
            >,
    );
    ContainerPrinter::<
        SequenceContainerOfImpl<
            __Cr_vector_a38e9<T, allocator<T>>,
            Domain<T>,
            list_CopyableAny,
            bool,
            __Cr_optional_15d95<bool>,
        >,
        Domain<T>,
    >::PrintCorpusValue_list_CopyableAny_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d554(
    domain: *const SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    corpus_value: *const vector_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_1da4::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_1da4);
    ContainerPrinter_c091::PrintCorpusValue_vector_i32_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e095(
    domain: *const SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    corpus_value: *const vector_JsType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_911b::internal_GetPrinter_const_99025(domain as *const ContainerOfImplBase_911b);
    {
        rt::temp!(t_1, vector_JsType);
        ContainerOfImplBase_911b::GetValue(t_1.p(), domain as *const ContainerOfImplBase_911b, corpus_value);
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_0b82(
    domain: *const SequenceContainerOfImpl_vector_u8_7bbb,
    corpus_value: *const list_tuple_i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_d4a7::internal_GetPrinter_const_99025(domain as *const ContainerOfImplBase_d4a7);
    {
        rt::temp!(t_1, vector_JsType);
        ContainerOfImplBase_d4a7::internal_GetValue_list_tuple_i8_ref_const_c111f(
            t_1.p(),
            domain as *const ContainerOfImplBase_d4a7,
            corpus_value,
        );
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_f6c0(
    domain: *const SequenceContainerOfImpl_vector_u8_8317,
    corpus_value: *const list_ff33,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_128c::internal_GetPrinter_const_99025(domain as *const ContainerOfImplBase_128c);
    {
        rt::temp!(t_1, vector_JsType);
        ContainerOfImplBase_128c::internal_GetValue_list_ff33_ref_const_76247(
            t_1.p(),
            domain as *const ContainerOfImplBase_128c,
            corpus_value,
        );
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_71d4(
    domain: *const SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    corpus_value: *const vector_u16,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_c3e7::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_c3e7);
    ContainerPrinter_e6b8::PrintCorpusValue_vector_u16_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_6287(
    domain: *const SequenceContainerOfImpl_vector_u16_fd77,
    corpus_value: *const list_tuple_i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_4c38::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_4c38);
    ContainerPrinter::<SequenceContainerOfImpl_vector_u16_fd77, internal_MapImpl_Lambda_InRangeImpl_i8_ff510>::PrintCorpusValue_list_tuple_i8_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_bdc6(
    domain: *const SequenceContainerOfImpl_vector_u16_fa3a,
    corpus_value: *const list_ff33,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_0466::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_0466);
    ContainerPrinter::<SequenceContainerOfImpl_vector_u16_fa3a, MapImpl_Lambda_3ac6>::PrintCorpusValue_list_ff33_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_1fe6(
    domain: *const SequenceContainerOfImpl_cccd,
    corpus_value: *const list_tuple_ElementOfImplCorpusType_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_2a4c::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_2a4c);
    ContainerPrinter::<SequenceContainerOfImpl_cccd, AggregateOfImpl_DriverActionSpec_3f17>::PrintCorpusValue_list_tuple_ElementOfImplCorpusType_u8_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_aa23(
    domain: *const SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    corpus_value: *const list_tuple_u8_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_89a0::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_89a0);
    ContainerPrinter::<SequenceContainerOfImpl_vector_EdgeSpec_0b25, AggregateOfImpl_EdgeSpec_1_4dbe>::PrintCorpusValue_list_tuple_u8_ElementOfImplCorpusType_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b673(
    domain: *const SequenceContainerOfImpl_4edc,
    corpus_value: *const list_6dd3,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_db18::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_db18);
    ContainerPrinter::<SequenceContainerOfImpl_4edc, AggregateOfImpl_SourceModuleSpec_d111>::PrintCorpusValue_list_6dd3_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_f392(
    domain: *const SequenceContainerOfImpl_vector_StmtSpec_3667,
    corpus_value: *const list_db77,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_72c1::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_72c1);
    ContainerPrinter::<SequenceContainerOfImpl_vector_StmtSpec_3667, AggregateOfImpl_StmtSpec_1_041e>::PrintCorpusValue_list_db77_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_7ff8(
    domain: *const SequenceContainerOfImpl_0fef,
    corpus_value: *const list_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_eb73::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_eb73);
    ContainerPrinter::<SequenceContainerOfImpl_0fef, ElementOfImpl_SyntheticModuleKind>::PrintCorpusValue_list_ElementOfImplCorpusType_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_c7f8(
    domain: *const SequenceContainerOfImpl_vector_FieldType_ad7d,
    corpus_value: *const list_c801,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_806d::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_806d);
    ContainerPrinter::<SequenceContainerOfImpl_vector_FieldType_ad7d, AggregateOfImpl_FieldType_1_661c>::PrintCorpusValue_list_c801_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_80eb(
    domain: *const SequenceContainerOfImpl_6df2,
    corpus_value: *const list_24c3,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_7eda::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_7eda);
    ContainerPrinter::<SequenceContainerOfImpl_6df2, OneOfImpl_8399>::PrintCorpusValue_list_24c3_ref(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_1cfb(
    domain: *const SequenceContainerOfImpl_vector_SubType_db79,
    corpus_value: *const list_c7b7,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_3ae1::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_3ae1);
    ContainerPrinter::<SequenceContainerOfImpl_vector_SubType_db79, MapImpl_Lambda_4042>::PrintCorpusValue_list_c7b7_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_727d(
    domain: *const SequenceContainerOfImpl_vector_ValType_dc8a,
    corpus_value: *const list_98dd,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_3040::internal_GetPrinter_const_951c7(domain as *const ContainerOfImplBase_3040);
    ContainerPrinter::<SequenceContainerOfImpl_vector_ValType_dc8a, MapImpl_Lambda_5faa>::PrintCorpusValue_list_98dd_ref(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_811d(
    domain: *const VariantOfImpl_53a7,
    corpus_value: *const variant_ElementOfImplCorpusType_u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = VariantOfImpl_53a7::GetPrinter(domain);
    VariantPrinter_456d::PrintCorpusValue_7041(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_8540(
    domain: *const VariantOfImpl_fd79,
    corpus_value: *const variant_00fe,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = VariantOfImpl_fd79::GetPrinter(domain);
    VariantPrinter_fecb::PrintCorpusValue_cdd1(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_6041(
    domain: *const VariantOfImpl_8c94,
    corpus_value: *const variant_09ab,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = VariantOfImpl_8c94::GetPrinter(domain);
    VariantPrinter_70a0::PrintCorpusValue_a76e(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_InGrammarImpl_PatternNode(
    domain: *const InGrammarImpl_PatternNode,
    corpus_value: *const ASTNode,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InGrammarImpl_PatternNode::GetPrinter(domain);
    {
        rt::temp!(t_1, string);
        InGrammarImpl_PatternNode::GetValue(t_1.p(), domain, corpus_value);
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}
