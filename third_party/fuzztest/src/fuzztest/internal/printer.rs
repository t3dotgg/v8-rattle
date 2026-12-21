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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
    ThenSettleKind, WrapperKind,
};
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalI32VectorDictionaryEntry, OptionalMoveBaseStringDictionaryEntry, OptionalU16DictionaryEntry,
    OptionalU8DictionaryEntry, optional, optional_2,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleU8ListU8,
    tuple, tuple_13, tuple_4,
};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, VariantElementOfImplCorpusType, VariantVariant,
    __copy_constructor, __traits, __traits_2, __traits_3, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::tuple::{TupleElementOfImplCorpusTypeVariant, TupleStringBasicStringCopyableAny};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosure, IndirectDomain, OwningDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplOpKind,
    AggregateOfImplStringValue, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    GetValue, GetValueElementOfImplCorpusType, GetValueElementOfImplCorpusType_2, PrintUserValue, PrintUserValueI32,
    PrintUserValueI8, PrintUserValueString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    GetPrinter, GetPrinter_2, GetPrinter_3, GetPrinter_4, PrintFormattedAggregateValueI32, PrintValue, PrintValueI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBoolArbitraryImpl, MapImplConstructorOfClosure, MapImplGetValueClosure, MapImplNumTypeVariant,
    MapImplWasmOpcode, ReversibleMapImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{Index, OneOfImpl, OneOfImplMapImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{CallWith2Values, CallWith3Values, Call_4, SwitchClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterPrintCorpusValueClosure_2, AutodetectAggregatePrinter, ContainerPrinter,
    IntegralPrinter, MappedPrinter, StringPrinter, VariantPrinterPrintCorpusValueClosure,
};
use rt::{Place as _, Ptr, Text as _};

/// The mode that determines how a domain printer's formatting function should
/// format the value.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrintMode {
    /// The value should be formatted as human-readable.
    HumanReadable,
    /// The value should be formatted as valid source code, e.g., to appear in a
    /// reproducer test.
    SourceCode,
}

impl PrintMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::HumanReadable as i32 || number > Self::SourceCode as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Invokes PrintCorpusValue or PrintUserValue from the domain's type printer,
/// depending on what's available. It will automatically call GetValue if needed
/// for the PrintUserValue call.
pub unsafe fn print_value_domain<T: Copy>(
    domain: Ptr<Domain<T>>,
    corpus_value: Ptr<CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_value_indirect_domain(
    domain: Ptr<IndirectDomain>,
    corpus_value: Ptr<CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_value_owning_domain(
    domain: Ptr<OwningDomain>,
    corpus_value: Ptr<CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_aggregate_of_impl<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    const M: usize,
    const K: usize,
>(
    domain: Ptr<AggregateOfImpl4<T, N, U, V, W, X, Y>>,
    corpus_value: Ptr<Y>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl4<T, N, U, V, W, X, Y>: GetPrinter_3<U, V, W, X>,
    AggregatePrinter<AggregateOfImpl4<T, N, U, V, W, X, Y>, tuple_4<U, V, W, X>>:
        PrintCorpusValueWithValueI32<Y, Z, T2, T2_2, T2_3, M, K>,
{
    let printer = <AggregateOfImpl4<T, N, U, V, W, X, Y> as GetPrinter_3<U, V, W, X>>::get_printer(&domain);
    <AggregatePrinter<AggregateOfImpl4<T, N, U, V, W, X, Y>, tuple_4<U, V, W, X>> as PrintCorpusValueWithValueI32<
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        M,
        K,
    >>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_u8_array(
    domain: Ptr<AggregateOfImplU8InRangeImplU8>,
    corpus_value: Ptr<array<u8, 16>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_aggregate_of_impl_tuple<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: Ptr<AggregateOfImpl<T, N, U, V, W, X>>,
    corpus_value: Ptr<W>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl<T, N, U, V, W, X>: GetPrinter<X>,
    AggregatePrinter<AggregateOfImpl<T, N, U, V, W, X>, X>: PrintCorpusValueWithValue<W>,
{
    let printer = <AggregateOfImpl<T, N, U, V, W, X> as GetPrinter<X>>::get_printer(&domain);
    <AggregatePrinter<AggregateOfImpl<T, N, U, V, W, X>, X> as PrintCorpusValueWithValue<W>>::print_corpus_value(
        &printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_aggregate_of_impl_tuple_3<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    domain: Ptr<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>>,
    corpus_value: Ptr<tuple<X, Y, Z>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl3<T, N, U, V, W, X, Y, Z>: GetPrinter_4<U, V, W>,
    AggregatePrinter<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<U, V, W>>: PrintCorpusValueWithValue_2<X, Y, Z>,
{
    let printer = <AggregateOfImpl3<T, N, U, V, W, X, Y, Z> as GetPrinter_4<U, V, W>>::get_printer(&domain);
    <AggregatePrinter<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<U, V, W>> as PrintCorpusValueWithValue_2<
        X,
        Y,
        Z,
    >>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_aggregate_of_impl_tuple_2<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>(
    domain: Ptr<AggregateOfImpl1<T, N, U, V, W>>,
    corpus_value: Ptr<V>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl1<T, N, U, V, W>: GetPrinter_2<W>,
    AggregatePrinter<AggregateOfImpl1<T, N, U, V, W>, W>: PrintFormattedAggregateValueI32<V>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
        >,
{
    let printer = <AggregateOfImpl1<T, N, U, V, W> as GetPrinter_2<W>>::get_printer(&domain);
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_wasm_opcode_tuple(
    domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128>,
    corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_wasm_opcode_tuple_2(
    domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>,
    corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_source_module_spec(
    domain: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>,
    corpus_value: Ptr<TupleU8ListU8>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_bool(
    domain: Ptr<ArbitraryImplBool>,
    corpus_value: bool,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_bool(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_i8_arbitrary_impl(
    domain: Ptr<ArbitraryImpl<i8>>,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_i8(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_f64(domain: Ptr<ArbitraryImplF64>, corpus_value: f64, out: FormatRawSink, mode: PrintMode) {
    let printer = domain.get_printer();
    printer.print_user_value_f64(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_arbitrary_impl<T: Copy>(
    domain: Ptr<ArbitraryImpl<T>>,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = domain.get_printer();
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(&printer, domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_2<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: Ptr<Domain>,
    corpus_value: Ptr<T>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    U: rt::Destroy,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>: GetValue<U, T>,
    StringPrinter: PrintUserValueString<U>,
{
    let printer =
        domain.cast::<ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>>().get_printer_2();
    rt::object!(U, t => <ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X> as GetValue<U, T>>::get_value(&domain.cast::<ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>>(), t, corpus_value));
    <StringPrinter as PrintUserValueString<U>>::print_user_value(&printer, t, out, mode);
}

pub unsafe fn print_value<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: Ptr<Domain>,
    corpus_value: Ptr<T>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ContainerPrinter<Domain, V>: PrintCorpusValueWithVal<T>,
{
    let printer = domain.cast::<ContainerOfImplBase<Domain, U, V, T, W, X>>().get_printer();
    <ContainerPrinter<Domain, V> as PrintCorpusValueWithVal<T>>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_list<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: Ptr<Domain>,
    corpus_value: Ptr<list<T, allocator<T>>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Ptr<V>: PrintValueI32<T>,
{
    let printer = domain.cast::<ContainerOfImplBase<Domain, U, V, list<T, allocator<T>>>>().get_printer();
    printer.print_corpus_value_list::<T>(corpus_value, out, mode);
}

pub unsafe fn print_value_flag(
    domain: Ptr<BitFlagCombinationOfImpl>,
    corpus_value: Flag,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_flag(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_element_of_impl_3<T: Copy>(
    domain: Ptr<ElementOfImpl<T>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    T: rt::Destroy,
    ElementOfImpl<T>: GetValueElementOfImplCorpusType_2<T>,
{
    let printer = domain.get_printer_2();
    rt::object!(T, t => <ElementOfImpl<T> as GetValueElementOfImplCorpusType_2<T>>::get_value(&domain, t, corpus_value));
    printer.print_user_value(t, out, mode);
}

pub unsafe fn print_value_element_of_impl_4<T: Copy, U: Copy>(
    domain: Ptr<ElementOfImpl<T, U>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI8<T>,
    ElementOfImpl<T, U>: GetValueElementOfImplCorpusType<T>,
{
    let printer = domain.get_printer();
    <IntegralPrinter as PrintUserValueI8<T>>::print_user_value(
        &printer,
        <ElementOfImpl<T, U> as GetValueElementOfImplCorpusType<T>>::get_value(&domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl<T: Copy>(
    domain: Ptr<ElementOfImpl<T>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = domain.get_printer();
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(&printer, domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_u8_vector(
    domain: Ptr<ElementOfImpl<vector<u8, allocator<u8>>>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer_u8();
    rt::object!(vector<u8, allocator<u8>>, t = domain.get_value_element_of_impl_corpus_type(corpus_value));
    printer.print_user_value_u8(t, out, mode);
}

pub unsafe fn print_value_shared_flag(
    domain: Ptr<ElementOfImpl<SharedFlag>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer_2();
    printer.print_user_value(Ptr::to(&mut domain.get_value(corpus_value)), out, mode);
}

pub unsafe fn print_value_element_of_impl_2<T: Copy>(
    domain: Ptr<ElementOfImpl<T>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AutodetectAggregatePrinter: PrintUserValue<T>,
{
    let printer = domain.get_printer_3();
    <AutodetectAggregatePrinter as PrintUserValue<T>>::print_user_value(
        &printer,
        Ptr::to(&mut domain.get_value(corpus_value)),
        out,
        mode,
    );
}

pub unsafe fn print_value_generic_kind_element_of_impl(
    domain: Ptr<ElementOfImplGenericKind>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_generic_kind(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_wasm_opcode_element_of_impl(
    domain: Ptr<ElementOfImplWasmOpcode>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_wasm_opcode(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_filter_impl<T: Copy>(
    domain: Ptr<FilterImpl<T>>,
    corpus_value: Ptr<CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_i8_in_range_impl(
    domain: Ptr<InRangeImpl<i8>>,
    corpus_value: i8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_user_value_i8(domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_in_range_impl<T: Copy>(
    domain: Ptr<InRangeImpl<T>>,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = domain.get_printer();
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(&printer, domain.get_value(corpus_value), out, mode);
}

pub unsafe fn print_value_in_regexp_impl(
    domain: Ptr<InRegexpImpl>,
    corpus_value: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    rt::object!(string, t = domain.get_value(corpus_value));
    printer.print_user_value_string(t, out, mode);
}

pub unsafe fn print_value_map_impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    domain: Ptr<MapImpl<T, U, V, W, X, Y>>,
    corpus_value: Ptr<W>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    MappedPrinter<T, X>: PrintCorpusValue<W>,
{
    let printer = domain.get_printer();
    <MappedPrinter<T, X> as PrintCorpusValue<W>>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_ext_mul_pairwise_tree_closure(
    domain: Ptr<MapImplWasmOpcode>,
    corpus_value: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value::<_, FuzzExtMulPairwiseTree, 13>(corpus_value, out, mode);
}

pub unsafe fn print_value_constructor_of_closure<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    domain: Ptr<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>>,
    corpus_value: Ptr<tuple<X, Y, Z>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    MappedPrinter<ConstructorOfClosure<W, T, U, V>, tuple<T, U, V>>:
        PrintCorpusValueElementOfImplCorpusType<tuple<X, Y, Z>>,
{
    let printer = domain.get_printer();
    <MappedPrinter<ConstructorOfClosure<W, T, U, V>, tuple<T, U, V>> as PrintCorpusValueElementOfImplCorpusType<
        tuple<X, Y, Z>,
    >>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_one_of_impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
>(
    domain: Ptr<OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>>,
    corpus_value: Ptr<variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    SwitchClosure<
        4,
        VariantPrinterPrintCorpusValueClosure<
            tuple_4<T, U, V, W>,
            variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut VariantPrinterPrintCorpusValueClosure<
                tuple_4<T, U, V, W>,
                variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        ),
    >,
{
    let printer = domain.get_printer();
    printer.print_corpus_value_variant::<_, _, 4>(corpus_value, out, mode);
}

pub unsafe fn print_value_one_of_impl_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
    domain: Ptr<OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>>,
    corpus_value: Ptr<variant<__traits_3<X, Y, Z>, T2>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    SwitchClosure<3, VariantPrinterPrintCorpusValueClosure<tuple<T, U, V>, variant<__traits_3<X, Y, Z>, T2>>>:
        CallWith2Values<
            unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<tuple<T, U, V>, variant<__traits_3<X, Y, Z>, T2>>),
        >,
    variant<__traits_3<X, Y, Z>, T2>: Index,
{
    let printer = domain.get_printer();
    printer.print_corpus_value_variant::<_, _, 3>(corpus_value, out, mode);
}

pub unsafe fn print_value_recursion_group(
    domain: Ptr<OneOfImplRecursionGroup>,
    corpus_value: Ptr<VariantVariant>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value_variant::<_, _, 2>(corpus_value, out, mode);
}

pub unsafe fn print_value_flag_one_of_impl(
    domain: Ptr<OneOfImplFlag>,
    corpus_value: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_i32(
    domain: Ptr<OneOfImplI32>,
    corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_u32(
    domain: Ptr<OneOfImplU32>,
    corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_i8_one_of_impl(
    domain: Ptr<OneOfImplI8>,
    corpus_value: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_constructor_of_closure_one_of_impl(
    domain: Ptr<OneOfImplConstructorOfClosure>,
    corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value_tuple::<_, _, 2>(corpus_value, out, mode);
}

pub unsafe fn print_value_reversible_map_impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    domain: Ptr<ReversibleMapImpl<T, U, V, W, X, Y>>,
    corpus_value: Ptr<X>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    MappedPrinter<T, Y>: PrintCorpusValueU32<X>,
{
    let printer = domain.get_printer();
    <MappedPrinter<T, Y> as PrintCorpusValueU32<X>>::print_corpus_value(&printer, corpus_value, out, mode);
}

pub unsafe fn print_value_generic_kind_variant(
    domain: Ptr<VariantOfImplGenericKind>,
    corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value(corpus_value, out, mode);
}

pub unsafe fn print_value_function_type(
    domain: Ptr<VariantOfImplFunctionType>,
    corpus_value: Ptr<VariantElementOfImplCorpusType>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value_tuple::<_, _, 3>(corpus_value, out, mode);
}

pub unsafe fn print_value_num_type(
    domain: Ptr<VariantOfImplNumType>,
    corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    printer.print_corpus_value_tuple::<_, _, 2>(corpus_value, out, mode);
}

pub unsafe fn print_value_pattern_node(
    domain: Ptr<InGrammarImpl>,
    corpus_value: Ptr<ASTNode>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = domain.get_printer();
    rt::object!(string, t = domain.get_value(corpus_value));
    printer.print_user_value_string(t, out, mode);
}

pub trait PrintCorpusValueWithValueI32<T, U, V, W, X, const N: usize, const M: usize>: Sized {
    unsafe fn print_corpus_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueWithValue<T>: Sized {
    unsafe fn print_corpus_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueWithValue_2<T, U, V>: Sized {
    unsafe fn print_corpus_value(&self, v: Ptr<tuple<T, U, V>>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueWithVal<T>: Sized {
    unsafe fn print_corpus_value(&self, val: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValue<CorpusT>: Sized {
    unsafe fn print_corpus_value(&self, corpus_value: Ptr<CorpusT>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueU32<CorpusT>: Sized {
    unsafe fn print_corpus_value(&self, corpus_value: Ptr<CorpusT>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueElementOfImplCorpusType<T>: Sized {
    unsafe fn print_corpus_value(&self, corpus_value: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

impl<T: Copy> PrintValue<CopyableAny, (), (), (), (), 0, 0> for Ptr<Domain<T>> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) {
        print_value_domain::<T>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<IndirectDomain> as PrintValue<CopyableAny, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_value_indirect_domain);
rt::forward!(Ptr<OwningDomain> as PrintValue<CopyableAny, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_value_owning_domain);

impl<
    Y: Copy,
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    const M: usize,
    const K: usize,
> PrintValue<Y, Z, T2, T2_2, T2_3, M, K> for Ptr<AggregateOfImpl4<T, N, U, V, W, X, Y>>
where
    AggregateOfImpl4<T, N, U, V, W, X, Y>: GetPrinter_3<U, V, W, X>,
    AggregatePrinter<AggregateOfImpl4<T, N, U, V, W, X, Y>, tuple_4<U, V, W, X>>:
        PrintCorpusValueWithValueI32<Y, Z, T2, T2_2, T2_3, M, K>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<Y>, out: FormatRawSink, mode: PrintMode) {
        print_value_aggregate_of_impl::<T, N, U, V, W, X, Y, Z, T2, T2_2, T2_3, M, K>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<AggregateOfImplU8InRangeImplU8> as PrintValue<array<u8, 16>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<array<u8, 16>>, out: FormatRawSink, mode: PrintMode) = print_value_u8_array);

impl<W: Copy, T: Copy, const N: i32, U: Copy, V: Copy, X: Copy> PrintValue<W, (), (), (), (), 0, 0>
    for Ptr<AggregateOfImpl<T, N, U, V, W, X>>
where
    AggregateOfImpl<T, N, U, V, W, X>: GetPrinter<X>,
    AggregatePrinter<AggregateOfImpl<T, N, U, V, W, X>, X>: PrintCorpusValueWithValue<W>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<W>, out: FormatRawSink, mode: PrintMode) {
        print_value_aggregate_of_impl_tuple::<T, N, U, V, W, X>(domain, corpus_value, out, mode)
    }
}

impl<X: Copy, Y: Copy, Z: Copy, T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>
    PrintValue<tuple<X, Y, Z>, (), (), (), (), 0, 0> for Ptr<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>>
where
    AggregateOfImpl3<T, N, U, V, W, X, Y, Z>: GetPrinter_4<U, V, W>,
    AggregatePrinter<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<U, V, W>>: PrintCorpusValueWithValue_2<X, Y, Z>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<tuple<X, Y, Z>>, out: FormatRawSink, mode: PrintMode) {
        print_value_aggregate_of_impl_tuple_3::<T, N, U, V, W, X, Y, Z>(domain, corpus_value, out, mode)
    }
}

impl<V: Copy, T: Copy, const N: i32, U: Copy, W: Copy> PrintValue<V, (), (), (), (), 0, 0>
    for Ptr<AggregateOfImpl1<T, N, U, V, W>>
where
    AggregateOfImpl1<T, N, U, V, W>: GetPrinter_2<W>,
    AggregatePrinter<AggregateOfImpl1<T, N, U, V, W>, W>: PrintFormattedAggregateValueI32<V>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<V>, out: FormatRawSink, mode: PrintMode) {
        print_value_aggregate_of_impl_tuple_2::<T, N, U, V, W>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128> as PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>, out: FormatRawSink, mode: PrintMode) = print_value_wasm_opcode_tuple);
rt::forward!(Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> as PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_wasm_opcode_tuple_2);
rt::forward!(Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec> as PrintValue<TupleU8ListU8, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<TupleU8ListU8>, out: FormatRawSink, mode: PrintMode) = print_value_source_module_spec);
rt::forward!(Ptr<ArbitraryImplBool> as PrintValueI32<bool>: print_value(domain: Self, corpus_value: bool, out: FormatRawSink, mode: PrintMode) = print_value_bool);
rt::forward!(Ptr<ArbitraryImpl<i8>> as PrintValueI32<i8>: print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) = print_value_i8_arbitrary_impl);
rt::forward!(Ptr<ArbitraryImplF64> as PrintValueI32<f64>: print_value(domain: Self, corpus_value: f64, out: FormatRawSink, mode: PrintMode) = print_value_f64);
rt::forward!(Ptr<ArbitraryImpl<i32>> as PrintValueI32<i32>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value_arbitrary_impl::<i32>);
rt::forward!(Ptr<ArbitraryImpl<u8>> as PrintValueI32<u8>: print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) = print_value_arbitrary_impl::<u8>);
rt::forward!(Ptr<ArbitraryImpl<u32>> as PrintValueI32<u32>: print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) = print_value_arbitrary_impl::<u32>);
rt::forward!(Ptr<ArbitraryImpl<u16>> as PrintValueI32<u16>: print_value(domain: Self, corpus_value: u16, out: FormatRawSink, mode: PrintMode) = print_value_arbitrary_impl::<u16>);
rt::forward!(Ptr<ArbitraryImplString> as PrintValue<string, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<string>, out: FormatRawSink, mode: PrintMode) = print_value_2::<ArbitraryImplString, string, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(Ptr<SequenceContainerOfImplI8ArbitraryImpl> as PrintValue<string, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<string>, out: FormatRawSink, mode: PrintMode) = print_value_2::<SequenceContainerOfImplI8ArbitraryImpl, string, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(Ptr<SequenceContainerOfImplI8InRangeImpl> as PrintValue<string, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<string>, out: FormatRawSink, mode: PrintMode) = print_value_2::<SequenceContainerOfImplI8InRangeImpl, string, string, InRangeImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(Ptr<SequenceContainerOfImplU8> as PrintValue<vector<u8, allocator<u8>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<vector<u8, allocator<u8>>>, out: FormatRawSink, mode: PrintMode) = print_value_2::<SequenceContainerOfImplU8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, ArbitraryImpl<u8>, ContainerDictionary<vector<u8, allocator<u8>>>, OptionalU8DictionaryEntry>);

impl<T: Copy, U: Copy, V: Copy> PrintValue<list<T, allocator<T>>, (), (), (), (), 0, 0>
    for Ptr<
        SequenceContainerOfImpl<
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            list<T, allocator<T>>,
        >,
    >
where
    MapImplGetValueClosure<MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>, T>: Call_4<u8>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<list<T, allocator<T>>>, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<
            SequenceContainerOfImpl<
                vector<u8, allocator<u8>>,
                MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            bool,
            optional_2<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>> as PrintValue<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, out: FormatRawSink, mode: PrintMode) = print_value::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, MapValueString, AggregateOfImplStringValue, bool, optional_2<bool>>);

impl<T: Copy> PrintValue<list<CopyableAny, allocator<CopyableAny>>, (), (), (), (), 0, 0>
    for Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            list<CopyableAny, allocator<CopyableAny>>,
            vector<T, allocator<T>>,
            Domain<T>,
            bool,
            optional_2<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<SequenceContainerOfImplI32> as PrintValue<vector<i32, allocator<i32>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<vector<i32, allocator<i32>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplI32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, InRangeImpl<i32>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry>);
rt::forward!(Ptr<SequenceContainerOfImplU16> as PrintValue<vector<u16, allocator<u16>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<vector<u16, allocator<u16>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplU16, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, ArbitraryImpl<u16>, ContainerDictionary<vector<u16, allocator<u16>>>, OptionalU16DictionaryEntry>);

impl<T: Copy, U: Copy, V: Copy> PrintValue<list<T, allocator<T>>, (), (), (), (), 0, 0>
    for Ptr<
        SequenceContainerOfImpl<
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
            list<T, allocator<T>>,
        >,
    >
where
    MappedPrinter<ArbitraryBytesClosure<u16>, V>: PrintCorpusValue<T>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<list<T, allocator<T>>>, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            SequenceContainerOfImpl<
                vector<u16, allocator<u16>>,
                MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
            bool,
            optional_2<bool>,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> PrintValue<list<T, allocator<T>>, (), (), (), (), 0, 0>
    for Ptr<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            list<T, allocator<T>>,
        >,
    >
where
    AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>: GetPrinter<X>,
    AggregatePrinter<AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>, X>:
        PrintCorpusValueWithValue<T>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<list<T, allocator<T>>>, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<U, allocator<U>>,
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            bool,
            optional_2<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<SequenceContainerOfImplSourceModuleSpec> as PrintValue<list<TupleU8ListU8, allocator<TupleU8ListU8>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplSourceModuleSpec, list<TupleU8ListU8, allocator<TupleU8ListU8>>, vector<SourceModuleSpec, allocator<SourceModuleSpec>>, AggregateOfImplU8InRangeImplSourceModuleSpec, bool, optional_2<bool>>);
rt::forward!(Ptr<SequenceContainerOfImplStmtSpec> as PrintValue<ListElementOfImplCorpusType, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<ListElementOfImplCorpusType>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplStmtSpec, ListElementOfImplCorpusType, vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, bool, optional_2<bool>>);
rt::forward!(Ptr<SequenceContainerOfImplRecursionGroup> as PrintValue<list<VariantVariant, allocator<VariantVariant>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<VariantVariant, allocator<VariantVariant>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplRecursionGroup, list<VariantVariant, allocator<VariantVariant>>, vector<RecursionGroup, allocator<RecursionGroup>>, OneOfImplRecursionGroup, bool, optional_2<bool>>);
rt::forward!(Ptr<SequenceContainerOfImplConstructorOfClosureSubType> as PrintValue<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplConstructorOfClosureSubType, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, vector<SubType, allocator<SubType>>, MapImplBoolArbitraryImpl, bool, optional_2<bool>>);
rt::forward!(Ptr<SequenceContainerOfImplConstructorOfClosureValType> as PrintValue<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, out: FormatRawSink, mode: PrintMode) = print_value::<SequenceContainerOfImplConstructorOfClosureValType, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, vector<ValType, allocator<ValType>>, MapImplNumTypeVariant, bool, optional_2<bool>>);
rt::forward!(Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>> as PrintValue<list<i32, allocator<i32>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<i32, allocator<i32>>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, i32, SetI32AllocatorI32, InRangeImpl<i32>>);
rt::forward!(Ptr<SequenceContainerOfImplSyntheticModuleKind> as PrintValue<list<ElementOfImplCorpusType, allocator<usize>>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<SequenceContainerOfImplSyntheticModuleKind, ElementOfImplCorpusType, vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, ElementOfImpl<SyntheticModuleKind>>);
rt::forward!(Ptr<BitFlagCombinationOfImpl> as PrintValueI32<Flag>: print_value(domain: Self, corpus_value: Flag, out: FormatRawSink, mode: PrintMode) = print_value_flag);
rt::forward!(Ptr<ElementOfImpl<Value>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_3::<Value>);
rt::forward!(Ptr<ElementOfImpl<vector<u16, allocator<u16>>>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_3::<vector<u16, allocator<u16>>>);
rt::forward!(Ptr<ElementOfImpl<bool, VectorBool>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_4::<bool, VectorBool>);
rt::forward!(Ptr<ElementOfImpl<i8>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_4::<i8, vector<i8, allocator<i8>>>);
rt::forward!(Ptr<ElementOfImpl<i32>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<i32>);
rt::forward!(Ptr<ElementOfImpl<u32>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<u32>);
rt::forward!(Ptr<ElementOfImpl<DefaultExportKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<DefaultExportKind>);
rt::forward!(Ptr<ElementOfImpl<DriverActionKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<DriverActionKind>);
rt::forward!(Ptr<ElementOfImpl<EdgeKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<EdgeKind>);
rt::forward!(Ptr<ElementOfImpl<OpKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<OpKind>);
rt::forward!(Ptr<ElementOfImpl<SyntheticModuleKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<SyntheticModuleKind>);
rt::forward!(Ptr<ElementOfImpl<ThenSettleKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<ThenSettleKind>);
rt::forward!(Ptr<ElementOfImpl<WrapperKind>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<WrapperKind>);
rt::forward!(Ptr<ElementOfImpl<Nullability>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl::<Nullability>);
rt::forward!(Ptr<ElementOfImpl<vector<u8, allocator<u8>>>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_u8_vector);
rt::forward!(Ptr<ElementOfImpl<SharedFlag>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_shared_flag);
rt::forward!(Ptr<ElementOfImpl<FuzzExtMulPairwiseTree>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_2::<FuzzExtMulPairwiseTree>);
rt::forward!(Ptr<ElementOfImpl<ValueType>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_2::<ValueType>);
rt::forward!(Ptr<ElementOfImplGenericKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_generic_kind_element_of_impl);
rt::forward!(Ptr<ElementOfImplWasmOpcode> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_wasm_opcode_element_of_impl);

impl<T: Copy> PrintValue<CopyableAny, (), (), (), (), 0, 0> for Ptr<FilterImpl<T>> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) {
        print_value_filter_impl::<T>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<InRangeImpl<i8>> as PrintValueI32<i8>: print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) = print_value_i8_in_range_impl);
rt::forward!(Ptr<InRangeImpl<i32>> as PrintValueI32<i32>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value_in_range_impl::<i32>);
rt::forward!(Ptr<InRangeImpl<u8>> as PrintValueI32<u8>: print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) = print_value_in_range_impl::<u8>);
rt::forward!(Ptr<InRangeImpl<u32>> as PrintValueI32<u32>: print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) = print_value_in_range_impl::<u32>);

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy, Y: Copy> PrintValue<W, (), (), (), (), 0, 0>
    for Ptr<MapImpl<T, U, V, W, X, Y>>
where
    MappedPrinter<T, X>: PrintCorpusValue<W>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<W>, out: FormatRawSink, mode: PrintMode) {
        print_value_map_impl::<T, U, V, W, X, Y>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<MapImplWasmOpcode> as PrintValue<tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>, out: FormatRawSink, mode: PrintMode) = print_value_ext_mul_pairwise_tree_closure);

impl<X: Copy, Y: Copy, Z: Copy, T: Copy, U: Copy, V: Copy, W: Copy> PrintValue<tuple<X, Y, Z>, (), (), (), (), 0, 0>
    for Ptr<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>>
where
    MappedPrinter<ConstructorOfClosure<W, T, U, V>, tuple<T, U, V>>:
        PrintCorpusValueElementOfImplCorpusType<tuple<X, Y, Z>>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<tuple<X, Y, Z>>, out: FormatRawSink, mode: PrintMode) {
        print_value_constructor_of_closure::<T, U, V, W, X, Y, Z>(domain, corpus_value, out, mode)
    }
}

impl<Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    PrintValue<
        variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
        (),
        (),
        (),
        (),
        0,
        0,
    > for Ptr<OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>>
where
    SwitchClosure<
        4,
        VariantPrinterPrintCorpusValueClosure<
            tuple_4<T, U, V, W>,
            variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut VariantPrinterPrintCorpusValueClosure<
                tuple_4<T, U, V, W>,
                variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: Ptr<variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_one_of_impl::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(domain, corpus_value, out, mode)
    }
}

impl<X: Copy, Y: Copy, Z: Copy, T2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    PrintValue<variant<__traits_3<X, Y, Z>, T2>, (), (), (), (), 0, 0>
    for Ptr<OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>>
where
    SwitchClosure<3, VariantPrinterPrintCorpusValueClosure<tuple<T, U, V>, variant<__traits_3<X, Y, Z>, T2>>>:
        CallWith2Values<
            unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<tuple<T, U, V>, variant<__traits_3<X, Y, Z>, T2>>),
        >,
    variant<__traits_3<X, Y, Z>, T2>: Index,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: Ptr<variant<__traits_3<X, Y, Z>, T2>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_one_of_impl_2::<T, U, V, W, X, Y, Z, T2>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<OneOfImplRecursionGroup> as PrintValue<VariantVariant, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<VariantVariant>, out: FormatRawSink, mode: PrintMode) = print_value_recursion_group);
rt::forward!(Ptr<OneOfImplFlag> as PrintValue<variant_3<__traits_2<Flag, Flag>, UnionFlag>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>, out: FormatRawSink, mode: PrintMode) = print_value_flag_one_of_impl);
rt::forward!(Ptr<OneOfImplI32> as PrintValue<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>, out: FormatRawSink, mode: PrintMode) = print_value_i32);
rt::forward!(Ptr<OneOfImplU32> as PrintValue<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>, out: FormatRawSink, mode: PrintMode) = print_value_u32);
rt::forward!(Ptr<OneOfImplI8> as PrintValue<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>, out: FormatRawSink, mode: PrintMode) = print_value_i8_one_of_impl);
rt::forward!(Ptr<OneOfImplConstructorOfClosure> as PrintValue<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, out: FormatRawSink, mode: PrintMode) = print_value_constructor_of_closure_one_of_impl);

impl<X: Copy, T: Copy, U: Copy, V: Copy, W: Copy, Y: Copy> PrintValue<X, (), (), (), (), 0, 0>
    for Ptr<ReversibleMapImpl<T, U, V, W, X, Y>>
where
    MappedPrinter<T, Y>: PrintCorpusValueU32<X>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Ptr<X>, out: FormatRawSink, mode: PrintMode) {
        print_value_reversible_map_impl::<T, U, V, W, X, Y>(domain, corpus_value, out, mode)
    }
}

rt::forward!(Ptr<VariantOfImplGenericKind> as PrintValue<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>, out: FormatRawSink, mode: PrintMode) = print_value_generic_kind_variant);
rt::forward!(Ptr<VariantOfImplFunctionType> as PrintValue<VariantElementOfImplCorpusType, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<VariantElementOfImplCorpusType>, out: FormatRawSink, mode: PrintMode) = print_value_function_type);
rt::forward!(Ptr<VariantOfImplNumType> as PrintValue<variant_2<8, CopyAssignmentElementOfImplCorpusType>, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>, out: FormatRawSink, mode: PrintMode) = print_value_num_type);
rt::forward!(Ptr<InGrammarImpl> as PrintValue<ASTNode, (), (), (), (), 0, 0>: print_value(domain: Self, corpus_value: Ptr<ASTNode>, out: FormatRawSink, mode: PrintMode) = print_value_pattern_node);
