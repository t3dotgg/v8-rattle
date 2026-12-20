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

use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Edge;
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32,
    tuple_list_tuple_string_CopyableAny, tuple_string, tuple_string_CopyableAny, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType,
    tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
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
    ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_i32, ArbitraryImpl_i8, ArbitraryImpl_string,
    ArbitraryImpl_u16, ArbitraryImpl_u32, ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl_map_string_Value_0029, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    ContainerOfImplBase_0466, ContainerOfImplBase_128c, ContainerOfImplBase_1892, ContainerOfImplBase_1da4,
    ContainerOfImplBase_2a4c, ContainerOfImplBase_3040, ContainerOfImplBase_3ae1, ContainerOfImplBase_4c38,
    ContainerOfImplBase_4c63, ContainerOfImplBase_69ee, ContainerOfImplBase_72c1, ContainerOfImplBase_7eda,
    ContainerOfImplBase_7ef9, ContainerOfImplBase_806d, ContainerOfImplBase_80f1, ContainerOfImplBase_89a0,
    ContainerOfImplBase_911b, ContainerOfImplBase_9389, ContainerOfImplBase_c3e7, ContainerOfImplBase_d0f4,
    ContainerOfImplBase_d4a7, ContainerOfImplBase_db18, ContainerOfImplBase_eb73, SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2, SequenceContainerOfImpl_a678,
    SequenceContainerOfImpl_cccd, SequenceContainerOfImpl_string_ArbitraryImpl_i8,
    SequenceContainerOfImpl_string_InRangeImpl_i8, SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    SequenceContainerOfImpl_vector_FieldType_ad7d, SequenceContainerOfImpl_vector_Module_Domain_Module,
    SequenceContainerOfImpl_vector_StmtSpec_3667, SequenceContainerOfImpl_vector_SubType_db79,
    SequenceContainerOfImpl_vector_ValType_dc8a, SequenceContainerOfImpl_vector_Value_Domain_Value,
    SequenceContainerOfImpl_vector_i32_InRangeImpl_i32, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    SequenceContainerOfImpl_vector_u16_fa3a, SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u8_7bbb, SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain_Flags, Domain_Float32, Domain_FuzzBinopOp, Domain_FuzzExtMulPairwiseTree, Domain_Module, Domain_Simd128,
    Domain_Value, Domain_vector_u16, Domain_vector_u8, GenericPrinter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_1128, DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64,
    DomainBase_ArbitraryImpl_i32_i32, DomainBase_ArbitraryImpl_i8_i8, DomainBase_ArbitraryImpl_u16_u16,
    DomainBase_ArbitraryImpl_u32_u32, DomainBase_ArbitraryImpl_u8_u8, DomainBase_InRangeImpl_i32_i32,
    DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32, DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplCorpusType, ElementOfImpl_DefaultExportKind, ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind,
    ElementOfImpl_FuzzExtMulPairwiseTree, ElementOfImpl_GenericKind, ElementOfImpl_Nullability, ElementOfImpl_OpKind,
    ElementOfImpl_SharedFlag, ElementOfImpl_SyntheticModuleKind, ElementOfImpl_ThenSettleKind, ElementOfImpl_Value,
    ElementOfImpl_ValueType, ElementOfImpl_WasmOpcode, ElementOfImpl_WrapperKind, ElementOfImpl_bool,
    ElementOfImpl_i32, ElementOfImpl_i8, ElementOfImpl_u32, ElementOfImpl_vector_u16, ElementOfImpl_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::{
    FilterImpl_Flags, FilterImpl_vector_FuzzBinopOp,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{
    InRangeImpl_i32, InRangeImpl_i8, InRangeImpl_u32, InRangeImpl_u8,
};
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
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter_0c9f, AggregatePrinter_0f92, AggregatePrinter_14a4, AggregatePrinter_166f, AggregatePrinter_19d5,
    AggregatePrinter_22ca, AggregatePrinter_2943, AggregatePrinter_2f23, AggregatePrinter_2f53, AggregatePrinter_3236,
    AggregatePrinter_3863, AggregatePrinter_3a62, AggregatePrinter_4064, AggregatePrinter_4080, AggregatePrinter_41fb,
    AggregatePrinter_4957, AggregatePrinter_4cc5, AggregatePrinter_4fe4, AggregatePrinter_59c2, AggregatePrinter_5e45,
    AggregatePrinter_6002, AggregatePrinter_69c2, AggregatePrinter_70d8, AggregatePrinter_8164, AggregatePrinter_9136,
    AggregatePrinter_9d32, AggregatePrinter_9e05, AggregatePrinter_9fb8, AggregatePrinter_a05a, AggregatePrinter_bb20,
    AggregatePrinter_bcc3, AggregatePrinter_d1b5, AggregatePrinter_d3af, AggregatePrinter_da80, AggregatePrinter_f425,
    AggregatePrinter_f465, AggregatePrinter_fd57, AggregatePrinter_fe15, AutodetectAggregatePrinter,
    ContainerPrinter_0777, ContainerPrinter_0d2f, ContainerPrinter_25f2, ContainerPrinter_37a4, ContainerPrinter_5806,
    ContainerPrinter_5d9e, ContainerPrinter_66ba, ContainerPrinter_71f7, ContainerPrinter_93d4, ContainerPrinter_b311,
    ContainerPrinter_c091, ContainerPrinter_c77d, ContainerPrinter_c790, ContainerPrinter_d98b, ContainerPrinter_de26,
    ContainerPrinter_e6b8, ContainerPrinter_e6da, ContainerPrinter_f892, FloatingPrinter, IntegralPrinter,
    MappedPrinter_Lambda_116f, MappedPrinter_Lambda_1552, MappedPrinter_Lambda_4ce7, MappedPrinter_Lambda_6af3,
    MappedPrinter_Lambda_82ab, MappedPrinter_Lambda_83de, MappedPrinter_Lambda_8b28, MappedPrinter_Lambda_9663,
    MappedPrinter_Lambda_ArbitraryImpl_bool, MappedPrinter_Lambda_ArbitraryImpl_f64,
    MappedPrinter_Lambda_ArbitraryImpl_string, MappedPrinter_Lambda_ArbitraryImpl_u32,
    MappedPrinter_Lambda_InRangeImpl_i32, MappedPrinter_Lambda_a1cf, MappedPrinter_Lambda_c74d,
    MappedPrinter_fn_Domain_Value, MappedPrinter_fn_b300, MappedPrinter_fn_e17f, UnknownPrinter, VariantPrinter_13de,
    VariantPrinter_1b4b, VariantPrinter_250b, VariantPrinter_456d, VariantPrinter_70a0,
    VariantPrinter_Domain_Value_ad88, VariantPrinter_Domain_Value_c3ea, VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8,
    VariantPrinter_a002, VariantPrinter_b0fb, VariantPrinter_c13d, VariantPrinter_e039, VariantPrinter_f640,
    VariantPrinter_fecb, internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec,
    internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf,
};

// The mode that determines how a domain printer's formatting function should
// format the value.
pub type PrintMode = i32;
pub mod print_mode {
    pub const kHumanReadable: i32 = 0;
    pub const kSourceCode: i32 = 1;
}

// Invokes PrintCorpusValue or PrintUserValue from the domain's type printer,
// depending on what's available. It will automatically call GetValue if needed
// for the PrintUserValue call.
pub unsafe fn PrintValue_Domain_Value(
    domain: *const Domain_Value,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_Value::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_vector_u8(
    domain: *const Domain_vector_u8,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_vector_u8::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_vector_u16(
    domain: *const Domain_vector_u16,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_vector_u16::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_Flags(
    domain: *const Domain_Flags,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_Flags::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_Float32(
    domain: *const Domain_Float32,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_Float32::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_Simd128(
    domain: *const Domain_Simd128,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_Simd128::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_FuzzBinopOp(
    domain: *const Domain_FuzzBinopOp,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_FuzzBinopOp::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_FuzzExtMulPairwiseTree(
    domain: *const Domain_FuzzExtMulPairwiseTree,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_FuzzExtMulPairwiseTree::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_Domain_Module(
    domain: *const Domain_Module,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = Domain_Module::GetPrinter(domain);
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
    corpus_value: *const array_i32_4,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_i32_4_0_8b08::GetPrinter(domain);
    AggregatePrinter_166f::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4ae1(
    domain: *const AggregateOfImpl_array_u8_16_0_89f1,
    corpus_value: *const array_u8_16,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_u8_16_0_89f1::GetPrinter(domain);
    AggregatePrinter_fd57::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_98cb(
    domain: *const AggregateOfImpl_array_Simd128_2_fa4c,
    corpus_value: *const tuple_CopyableAny_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_2_fa4c::GetPrinter(domain);
    AggregatePrinter_22ca::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_0881(
    domain: *const AggregateOfImpl_array_Simd128_3_fe02,
    corpus_value: *const tuple_CopyableAny_aefe,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_3_fe02::GetPrinter(domain);
    AggregatePrinter_a05a::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d381(
    domain: *const AggregateOfImpl_array_Simd128_4_f915,
    corpus_value: *const tuple_CopyableAny_7dda,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_array_Simd128_4_f915::GetPrinter(domain);
    AggregatePrinter_da80::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1bbc(
    domain: *const AggregateOfImpl_22b7,
    corpus_value: *const tuple_string_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_22b7::GetPrinter(domain);
    AggregatePrinter_5e45::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_8dd8(
    domain: *const AggregateOfImpl_a415,
    corpus_value: *const tuple_i32_i32_vector_u8_bool,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_a415::GetPrinter(domain);
    AggregatePrinter_14a4::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_97c6(
    domain: *const AggregateOfImpl_daa3,
    corpus_value: *const tuple_i32_i32_vector_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_daa3::GetPrinter(domain);
    AggregatePrinter_0f92::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2d5d(
    domain: *const AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    corpus_value: *const tuple_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_i32_0_InRangeImpl_i32::GetPrinter(domain);
    AggregatePrinter_d3af::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e18a(
    domain: *const AggregateOfImpl_0eec,
    corpus_value: *const tuple_8356,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0eec::GetPrinter(domain);
    AggregatePrinter_4fe4::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2b08(
    domain: *const AggregateOfImpl_0700,
    corpus_value: *const tuple_list_i32_list_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0700::GetPrinter(domain);
    AggregatePrinter_4957::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_5baa(
    domain: *const AggregateOfImpl_ef16,
    corpus_value: *const tuple_string_string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ef16::GetPrinter(domain);
    AggregatePrinter_69c2::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_15a5(
    domain: *const AggregateOfImpl_fd18,
    corpus_value: *const tuple_ASTNode_CopyableAny_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_fd18::GetPrinter(domain);
    AggregatePrinter_2f23::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_92aa(
    domain: *const AggregateOfImpl_6a30,
    corpus_value: *const tuple_ASTNode_CopyableAny_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_6a30::GetPrinter(domain);
    AggregatePrinter_3236::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1cbd(
    domain: *const AggregateOfImpl_tuple_string_0_cf4a,
    corpus_value: *const tuple_string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_string_0_cf4a::GetPrinter(domain);
    AggregatePrinter_41fb::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_9e68(
    domain: *const AggregateOfImpl_tuple_string_0_4be0,
    corpus_value: *const tuple_tuple_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_tuple_string_0_4be0::GetPrinter(domain);
    AggregatePrinter_bb20::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b808(
    domain: *const AggregateOfImpl_85b5,
    corpus_value: *const tuple_vector_i32_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_85b5::GetPrinter(domain);
    AggregatePrinter_70d8::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_f024(
    domain: *const AggregateOfImpl_0512,
    corpus_value: *const tuple_list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_0512::GetPrinter(domain);
    AggregatePrinter_3a62::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_57ab(
    domain: *const AggregateOfImpl_c116,
    corpus_value: *const tuple_59d1,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_c116::GetPrinter(domain);
    AggregatePrinter_bcc3::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_0a26(
    domain: *const AggregateOfImpl_a0e1,
    corpus_value: *const tuple_292b,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_a0e1::GetPrinter(domain);
    AggregatePrinter_d1b5::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_86b0(
    domain: *const AggregateOfImpl_fdc7,
    corpus_value: *const tuple_b38f,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_fdc7::GetPrinter(domain);
    AggregatePrinter_59c2::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3ddc(
    domain: *const AggregateOfImpl_501d,
    corpus_value: *const tuple_1705,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_501d::GetPrinter(domain);
    AggregatePrinter_0c9f::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1956(
    domain: *const AggregateOfImpl_860a,
    corpus_value: *const tuple_c20e,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_860a::GetPrinter(domain);
    AggregatePrinter_9136::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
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
    let printer = AggregateOfImpl_DriverActionSpec_3f17::GetPrinter(domain);
    AggregatePrinter_3863::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_74c8(
    domain: *const AggregateOfImpl_EdgeSpec_1_4dbe,
    corpus_value: *const tuple_u8_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_EdgeSpec_1_4dbe::GetPrinter(domain);
    AggregatePrinter_fe15::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_fafb(
    domain: *const AggregateOfImpl_ModuleGraphSpec_b23a,
    corpus_value: *const tuple_fff1,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ModuleGraphSpec_b23a::GetPrinter(domain);
    AggregatePrinter_9fb8::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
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
    let printer = AggregateOfImpl_StmtSpec_1_041e::GetPrinter(domain);
    AggregatePrinter_4cc5::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d939(
    domain: *const AggregateOfImpl_ThenExportSpec_1_e32b,
    corpus_value: *const tuple_225c,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ThenExportSpec_1_e32b::GetPrinter(domain);
    AggregatePrinter_19d5::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b206(
    domain: *const AggregateOfImpl_ArrayType_1_e6c3,
    corpus_value: *const tuple_07ea,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_ArrayType_1_e6c3::GetPrinter(domain);
    AggregatePrinter_4080::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_2363(
    domain: *const AggregateOfImpl_FieldType_1_661c,
    corpus_value: *const tuple_f893,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_FieldType_1_661c::GetPrinter(domain);
    AggregatePrinter_2943::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_190b(
    domain: *const AggregateOfImpl_FunctionType_1_8b68,
    corpus_value: *const tuple_4b37,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_FunctionType_1_8b68::GetPrinter(domain);
    AggregatePrinter_6002::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e1e9(
    domain: *const AggregateOfImpl_Module_1_7774,
    corpus_value: *const tuple_44cc,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_Module_1_7774::GetPrinter(domain);
    AggregatePrinter_9e05::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_9354(
    domain: *const AggregateOfImpl_NumType_1_7ad2,
    corpus_value: *const tuple_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_NumType_1_7ad2::GetPrinter(domain);
    AggregatePrinter_8164::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_5819(
    domain: *const AggregateOfImpl_RecursionGroup_1_5817,
    corpus_value: *const tuple_7018,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_RecursionGroup_1_5817::GetPrinter(domain);
    AggregatePrinter_2f53::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3bc0(
    domain: *const AggregateOfImpl_StructType_1_323a,
    corpus_value: *const tuple_a178,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImpl_StructType_1_323a::GetPrinter(domain);
    AggregatePrinter_f465::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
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
    domain: *const ArbitraryImpl_i8,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_i8::GetPrinter(domain);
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
    domain: *const ArbitraryImpl_i32,
    corpus_value: i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_i32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        DomainBase_ArbitraryImpl_i32_i32::GetValue(domain as *const DomainBase_ArbitraryImpl_i32_i32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_string(
    domain: *const ArbitraryImpl_string,
    corpus_value: *const string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_80f1::GetPrinter(domain as *const ContainerOfImplBase_80f1);
    {
        rt::temp!(t_1, string);
        ContainerOfImplBase_80f1::GetValue(t_1.p(), domain as *const ContainerOfImplBase_80f1, corpus_value);
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ArbitraryImpl_u8(
    domain: *const ArbitraryImpl_u8,
    corpus_value: u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_u8::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u8(
        &raw const printer,
        DomainBase_ArbitraryImpl_u8_u8::GetValue(domain as *const DomainBase_ArbitraryImpl_u8_u8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_u32(
    domain: *const ArbitraryImpl_u32,
    corpus_value: u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_u32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        DomainBase_ArbitraryImpl_u32_u32::GetValue(domain as *const DomainBase_ArbitraryImpl_u32_u32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ArbitraryImpl_u16(
    domain: *const ArbitraryImpl_u16,
    corpus_value: u16,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ArbitraryImpl_u16::GetPrinter(domain);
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
    let printer = ContainerOfImplBase_7ef9::GetPrinter(domain as *const ContainerOfImplBase_7ef9);
    ContainerPrinter_5806::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e06d(
    domain: *const AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    corpus_value: *const list_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_9389::GetPrinter(domain as *const ContainerOfImplBase_9389);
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
    domain: *const ElementOfImpl_Value,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl_Value::GetPrinter(domain);
    {
        rt::temp!(t_1, Value);
        ElementOfImpl_Value::GetValue(t_1.p(), domain, corpus_value);
        UnknownPrinter::PrintUserValue_Value(&raw mut printer, t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_bool(
    domain: *const ElementOfImpl_bool,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_bool::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_bool(
        &raw const printer,
        ElementOfImpl_bool::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_i8(
    domain: *const ElementOfImpl_i8,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_i8::GetPrinter(domain);
    IntegralPrinter::PrintUserValue(&raw const printer, ElementOfImpl_i8::GetValue(domain, corpus_value), out, mode);
}

pub unsafe fn PrintValue_ElementOfImpl_i32(
    domain: *const ElementOfImpl_i32,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_i32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        ElementOfImpl_i32::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_vector_u8(
    domain: *const ElementOfImpl_vector_u8,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_vector_u8::GetPrinter(domain);
    {
        rt::temp!(t_1, vector_u8);
        ElementOfImpl_vector_u8::GetValue(t_1.p(), domain, corpus_value);
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_vector_u16(
    domain: *const ElementOfImpl_vector_u16,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl_vector_u16::GetPrinter(domain);
    {
        rt::temp!(t_1, __Cr_vector_u16_afb8d);
        ElementOfImpl_vector_u16::GetValue(t_1.p(), domain, corpus_value);
        UnknownPrinter::PrintUserValue_vector_u16(&raw mut printer, t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_ElementOfImpl_u32(
    domain: *const ElementOfImpl_u32,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_u32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        ElementOfImpl_u32::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_DefaultExportKind(
    domain: *const ElementOfImpl_DefaultExportKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_DefaultExportKind::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_DefaultExportKind(
        &raw const printer,
        ElementOfImpl_DefaultExportKind::GetValue(domain, corpus_value),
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
    let mut printer = ElementOfImpl_SharedFlag::GetPrinter(domain);
    UnknownPrinter::PrintUserValue_SharedFlag(
        &raw mut printer,
        &ElementOfImpl_SharedFlag::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_b9b8(
    domain: *const ElementOfImpl_FuzzExtMulPairwiseTree,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl_FuzzExtMulPairwiseTree::GetPrinter(domain);
    AutodetectAggregatePrinter::PrintUserValue_FuzzExtMulPairwiseTree(
        &raw mut printer,
        &ElementOfImpl_FuzzExtMulPairwiseTree::GetValue(domain, corpus_value),
        out,
        mode,
    );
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
    domain: *const ElementOfImpl_Nullability,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl_Nullability::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_Nullability(
        &raw const printer,
        ElementOfImpl_Nullability::GetValue(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_ElementOfImpl_ValueType(
    domain: *const ElementOfImpl_ValueType,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let mut printer = ElementOfImpl_ValueType::GetPrinter(domain);
    AutodetectAggregatePrinter::PrintUserValue_ValueType(
        &raw mut printer,
        &ElementOfImpl_ValueType::GetValue(domain, corpus_value),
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

pub unsafe fn PrintValue_FilterImpl_vector_FuzzBinopOp(
    domain: *const FilterImpl_vector_FuzzBinopOp,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = FilterImpl_vector_FuzzBinopOp::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_FilterImpl_Flags(
    domain: *const FilterImpl_Flags,
    corpus_value: *const CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = FilterImpl_Flags::GetPrinter(domain);
    GenericPrinter::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_InRangeImpl_i8(
    domain: *const InRangeImpl_i8,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl_i8::GetPrinter(domain);
    IntegralPrinter::PrintUserValue(
        &raw const printer,
        DomainBase_InRangeImpl_i8_i8::GetValue(domain as *const DomainBase_InRangeImpl_i8_i8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_i32(
    domain: *const InRangeImpl_i32,
    corpus_value: i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl_i32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_i32(
        &raw const printer,
        DomainBase_InRangeImpl_i32_i32::GetValue(domain as *const DomainBase_InRangeImpl_i32_i32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_u8(
    domain: *const InRangeImpl_u8,
    corpus_value: u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl_u8::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u8(
        &raw const printer,
        DomainBase_InRangeImpl_u8_u8::GetValue(domain as *const DomainBase_InRangeImpl_u8_u8, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRangeImpl_u32(
    domain: *const InRangeImpl_u32,
    corpus_value: u32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = InRangeImpl_u32::GetPrinter(domain);
    IntegralPrinter::PrintUserValue_u32(
        &raw const printer,
        DomainBase_InRangeImpl_u32_u32::GetValue(domain as *const DomainBase_InRangeImpl_u32_u32, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn PrintValue_InRegexpImpl(
    domain: *const InRegexpImpl,
    corpus_value: *const vector_Edge,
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
    corpus_value: *const tuple_bool,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_ArbitraryImpl_bool::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_bool::PrintCorpusValue_tuple_bool(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_Lambda_ArbitraryImpl_f64(
    domain: *const MapImpl_Lambda_ArbitraryImpl_f64,
    corpus_value: *const tuple_f64,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_ArbitraryImpl_f64::GetPrinter(domain);
    MappedPrinter_Lambda_ArbitraryImpl_f64::PrintCorpusValue_tuple_f64(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_bee8(
    domain: *const MapImpl_Lambda_ArbitraryImpl_string,
    corpus_value: *const tuple_string,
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
    corpus_value: *const tuple_variant_Flag_Flag,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_1679::GetPrinter(domain);
    MappedPrinter_Lambda_116f::PrintCorpusValue_tuple_variant_Flag_Flag(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__ad465(
    domain: *const internal_MapImpl_Lambda_InRangeImpl_i8_69b67,
    corpus_value: *const tuple_i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = internal_MapImpl_Lambda_InRangeImpl_i8_69b67::GetPrinter(domain);
    internal_MappedPrinter_Lambda_InRangeImpl_i8_f3bdf::PrintCorpusValue_tuple_i8(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn domain_implementor_PrintValue_MapImpl_Lambda_InRangeImpl_i8_MapImpl_Lambda_InRangeImpl_i8_ref_tuple_i8_ref__0a69f(
    domain: *const internal_MapImpl_Lambda_InRangeImpl_i8_ff510,
    corpus_value: *const tuple_i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = internal_MapImpl_Lambda_InRangeImpl_i8_ff510::GetPrinter(domain);
    internal_MappedPrinter_Lambda_InRangeImpl_i8_6c4ec::PrintCorpusValue_tuple_i8(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn PrintValue_0f65(
    domain: *const MapImpl_Lambda_06ff,
    corpus_value: *const tuple_e895,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_06ff::GetPrinter(domain);
    MappedPrinter_Lambda_9663::PrintCorpusValue_25f3(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_214f(
    domain: *const MapImpl_Lambda_3ac6,
    corpus_value: *const tuple_e895,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_3ac6::GetPrinter(domain);
    MappedPrinter_Lambda_c74d::PrintCorpusValue_24af(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_Lambda_InRangeImpl_i32(
    domain: *const MapImpl_Lambda_InRangeImpl_i32,
    corpus_value: *const tuple_i32,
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
    corpus_value: *const tuple_tuple_ElementOfImplCorpusType,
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
    corpus_value: *const tuple_8365,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_Lambda_5faa::GetPrinter(domain);
    MappedPrinter_Lambda_82ab::PrintCorpusValue_6e1b(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_4342(
    domain: *const MapImpl_fn_9d1d,
    corpus_value: *const tuple_list_tuple_string_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_fn_9d1d::GetPrinter(domain);
    MappedPrinter_fn_b300::PrintCorpusValue_6629(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b264(
    domain: *const MapImpl_fn_fb3d,
    corpus_value: *const tuple_list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImpl_fn_fb3d::GetPrinter(domain);
    MappedPrinter_fn_e17f::PrintCorpusValue_tuple_list_CopyableAny(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_MapImpl_fn_Domain_Value(
    domain: *const MapImpl_fn_Domain_Value,
    corpus_value: *const tuple_CopyableAny,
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
    corpus_value: *const variant_Flag_Flag,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = OneOfImpl_9ab7::GetPrinter(domain);
    VariantPrinter_250b::PrintCorpusValue_variant_Flag_Flag(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_95aa(
    domain: *const OneOfImpl_2538,
    corpus_value: *const variant_ElementOfImplCorpusType_i32,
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
    corpus_value: *const tuple_u32,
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
    MappedPrinter_Lambda_a1cf::PrintCorpusValue_tuple_array_i32_4(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_ea63(
    domain: *const SequenceContainerOfImpl_string_ArbitraryImpl_i8,
    corpus_value: *const string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_80f1::GetPrinter(domain as *const ContainerOfImplBase_80f1);
    {
        rt::temp!(t_1, string);
        ContainerOfImplBase_80f1::GetValue(t_1.p(), domain as *const ContainerOfImplBase_80f1, corpus_value);
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_2e3b(
    domain: *const SequenceContainerOfImpl_string_InRangeImpl_i8,
    corpus_value: *const string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_1892::GetPrinter(domain as *const ContainerOfImplBase_1892);
    {
        rt::temp!(t_1, string);
        ContainerOfImplBase_1892::GetValue(t_1.p(), domain as *const ContainerOfImplBase_1892, corpus_value);
        printer.PrintUserValue_string(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_507a(
    domain: *const SequenceContainerOfImpl_vector_Value_Domain_Value,
    corpus_value: *const list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_69ee::GetPrinter(domain as *const ContainerOfImplBase_69ee);
    ContainerPrinter_0d2f::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_d554(
    domain: *const SequenceContainerOfImpl_vector_i32_InRangeImpl_i32,
    corpus_value: *const vector_i32,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_1da4::GetPrinter(domain as *const ContainerOfImplBase_1da4);
    ContainerPrinter_c091::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_e095(
    domain: *const SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    corpus_value: *const vector_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_911b::GetPrinter(domain as *const ContainerOfImplBase_911b);
    {
        rt::temp!(t_1, vector_u8);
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
    let printer = ContainerOfImplBase_d4a7::GetPrinter(domain as *const ContainerOfImplBase_d4a7);
    {
        rt::temp!(t_1, vector_u8);
        ContainerOfImplBase_d4a7::GetValue(t_1.p(), domain as *const ContainerOfImplBase_d4a7, corpus_value);
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_f6c0(
    domain: *const SequenceContainerOfImpl_vector_u8_8317,
    corpus_value: *const list_ff33,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_128c::GetPrinter(domain as *const ContainerOfImplBase_128c);
    {
        rt::temp!(t_1, vector_u8);
        ContainerOfImplBase_128c::GetValue(t_1.p(), domain as *const ContainerOfImplBase_128c, corpus_value);
        printer.PrintUserValue_vector_u8(t_1.live(), out, mode);
    }
}

pub unsafe fn PrintValue_71d4(
    domain: *const SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    corpus_value: *const __Cr_vector_u16_afb8d,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_c3e7::GetPrinter(domain as *const ContainerOfImplBase_c3e7);
    ContainerPrinter_e6b8::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_6287(
    domain: *const SequenceContainerOfImpl_vector_u16_fd77,
    corpus_value: *const list_tuple_i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_4c38::GetPrinter(domain as *const ContainerOfImplBase_4c38);
    ContainerPrinter_93d4::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_bdc6(
    domain: *const SequenceContainerOfImpl_vector_u16_fa3a,
    corpus_value: *const list_ff33,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_0466::GetPrinter(domain as *const ContainerOfImplBase_0466);
    ContainerPrinter_37a4::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1fe6(
    domain: *const SequenceContainerOfImpl_cccd,
    corpus_value: *const list_tuple_ElementOfImplCorpusType_u8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_2a4c::GetPrinter(domain as *const ContainerOfImplBase_2a4c);
    ContainerPrinter_0777::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_aa23(
    domain: *const SequenceContainerOfImpl_vector_EdgeSpec_0b25,
    corpus_value: *const list_tuple_u8_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_89a0::GetPrinter(domain as *const ContainerOfImplBase_89a0);
    ContainerPrinter_d98b::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_b673(
    domain: *const SequenceContainerOfImpl_4edc,
    corpus_value: *const list_6dd3,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_db18::GetPrinter(domain as *const ContainerOfImplBase_db18);
    ContainerPrinter_c77d::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_f392(
    domain: *const SequenceContainerOfImpl_vector_StmtSpec_3667,
    corpus_value: *const list_db77,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_72c1::GetPrinter(domain as *const ContainerOfImplBase_72c1);
    ContainerPrinter_71f7::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_7ff8(
    domain: *const SequenceContainerOfImpl_0fef,
    corpus_value: *const list_ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_eb73::GetPrinter(domain as *const ContainerOfImplBase_eb73);
    ContainerPrinter_c790::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3fbb(
    domain: *const SequenceContainerOfImpl_a678,
    corpus_value: *const list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_d0f4::GetPrinter(domain as *const ContainerOfImplBase_d0f4);
    ContainerPrinter_de26::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_c7f8(
    domain: *const SequenceContainerOfImpl_vector_FieldType_ad7d,
    corpus_value: *const list_c801,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_806d::GetPrinter(domain as *const ContainerOfImplBase_806d);
    ContainerPrinter_e6da::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_3464(
    domain: *const SequenceContainerOfImpl_vector_Module_Domain_Module,
    corpus_value: *const list_CopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_4c63::GetPrinter(domain as *const ContainerOfImplBase_4c63);
    ContainerPrinter_25f2::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_80eb(
    domain: *const SequenceContainerOfImpl_6df2,
    corpus_value: *const list_24c3,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_7eda::GetPrinter(domain as *const ContainerOfImplBase_7eda);
    ContainerPrinter_f892::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_1cfb(
    domain: *const SequenceContainerOfImpl_vector_SubType_db79,
    corpus_value: *const list_c7b7,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_3ae1::GetPrinter(domain as *const ContainerOfImplBase_3ae1);
    ContainerPrinter_b311::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn PrintValue_727d(
    domain: *const SequenceContainerOfImpl_vector_ValType_dc8a,
    corpus_value: *const list_98dd,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase_3040::GetPrinter(domain as *const ContainerOfImplBase_3040);
    ContainerPrinter_5d9e::PrintCorpusValue(&raw const printer, corpus_value, out, mode);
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
