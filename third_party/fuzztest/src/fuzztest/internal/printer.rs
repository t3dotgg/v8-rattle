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
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, OpKind, SyntheticModuleKind,
    ThenSettleKind, WrapperKind,
};
use crate::lib::absl::functional::function_ref::{FunctionRef_13, New};
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::array::array;
use crate::lib::json::value::Value;
use crate::lib::list::{
    Begin, End_2, ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator, ListI32Allocator, ListString, ListU8TupleListTupleAllocator,
    ListVariant, list,
};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalStringDictionaryEntry, OptionalU8VectorDictionaryEntry, __optional_destruct_base, __optional_move_base,
    optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyStringBasicString,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleI32Array, tuple,
    tuple_2, tuple_3,
};
use crate::lib::variant::{
    Index, VariantCopyableAny, VariantFlag, VariantI8U16, VariantI8U8, VariantTupleListTupleVariantTupleListTuple,
    VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, __copy_assignment, __traits_2,
    variant, variant_2,
};
use crate::lib::vector::{
    VectorF64Allocator, VectorI32Allocator, VectorI8Allocator, VectorRecursionGroupAllocator,
    VectorRegexpDFAEdgeAllocator, VectorSourceModuleSpecAllocator, VectorStmtSpecAllocator, VectorSubTypeAllocator,
    VectorSyntheticModuleKindAllocator, VectorU16Allocator, VectorValTypeAllocator, VectorWasmType, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::ValType;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosure, ConstructorOfClosureValType, GetPrinter, IndirectDomain, OwningDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    arbitrary_impl, container_of_impl, element_of_impl, in_grammar_impl, map_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec,
    AggregateOfImplGetValueClosure, AggregateOfImplI32ArbitraryImplI32, AggregateOfImplStringArbitraryImplStringPair,
    AggregateOfImplSubType, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8InRangeImpl, AggregateOfImplValueType,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImplWrapperKind,
    AggregateOfImpl_2, AggregateOfImpl_3, AggregateOfImpl_4, Call, Call_2, Call_5, GetValue_2, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, ContainerOfImplBase, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain, GenericPrinter, PrintCorpusValue, PrintFormattedAggregateValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFlagBitFlagCombinationOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag, GetValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBool, MapImplConstructorOfClosure, MapImplF64, MapImplFlag, MapImplGetValueClosure, MapImplI32,
    MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplStringBasicString, MapImplU32, MapImplU8,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplMapImpl, OneOfImplRecursionGroup, OneOfImplU16,
    OneOfImplU8, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{ApplyIndex_10, ApplyIndex_9, SwitchClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterConstructorOfClosure, AggregatePrinterI32ElementOfImplOneOfImpl,
    AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosure_2,
    AggregatePrinterU8ArrayAggregateOfImpl, AggregatePrinterU8InRangeImpl, AggregatePrinter_2, AggregatePrinter_3,
    AggregatePrinter_4, AggregatePrinter_5, AutodetectAggregatePrinter, ContainerPrinter, FloatingPrinter,
    IntegralPrinter, MappedPrinter, MappedPrinterBool, MappedPrinterConstructorOfClosure, MappedPrinterF64,
    MappedPrinterI32, MappedPrinterPrintCorpusValueClosure, MappedPrinterPrintCorpusValueClosure_2,
    MappedPrinterStringBasicString, MappedPrinterU32, MappedPrinterU8, PrintUserValue, PrintUserValue_2,
    PrintUserValue_3, UnknownPrinter, VariantPrinter, VariantPrinterFunctionType, VariantPrinterGenericKind,
    VariantPrinterPrintCorpusValueClosure, VariantPrinterPrintCorpusValueClosureTuple, VariantPrinterU16,
    VariantPrinterU8, VariantPrinterValueValue, VariantPrinter_3,
};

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
    pub const fn print_mode(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Invokes PrintCorpusValue or PrintUserValue from the domain's type printer,
/// depending on what's available. It will automatically call GetValue if needed
/// for the PrintUserValue call.
pub unsafe fn print_value<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter<U>,
    U: PrintCorpusValue<T, V, W, X, Y>,
{
    let printer = <Domain as GetPrinter<U>>::get_printer(domain);
    <U as PrintCorpusValue<T, V, W, X, Y>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub trait PrintValue<T, U, V, W, X>: Sized {
    unsafe fn print_value(domain: Self, corpus_value: *const T, out: FormatRawSink, mode: PrintMode);
}

pub unsafe fn print_value_aggregate_of_impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: *const AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
    corpus_value: *const tuple_2<W, X>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>:
        GetPrinter<AggregatePrinter<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, U, V>>,
    FormatArgImpl: Init<T>,
    AggregateOfImplGetValueClosure<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>: Call<T, (), ()>,
{
    let printer = <AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X> as GetPrinter<
        AggregatePrinter<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, U, V>,
    >>::get_printer(domain);
    AggregatePrinter::<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, U, V>::print_corpus_value_2(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_2<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: arbitrary_impl::GetPrinter<U>,
    U: PrintUserValue_3<T>,
{
    let printer = <Domain as arbitrary_impl::GetPrinter<U>>::get_printer(domain);
    <U as PrintUserValue_3<T>>::print_user_value(
        &raw const printer,
        DomainBase::<Domain, T, T, V, V>::get_value(domain as *const DomainBase<Domain, T, T, V, V>, corpus_value),
        out,
        mode,
    );
}

pub trait PrintValue_2<T>: Sized {
    unsafe fn print_value(domain: Self, corpus_value: T, out: FormatRawSink, mode: PrintMode);
}

pub unsafe fn print_value_3<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: arbitrary_impl::GetPrinter<IntegralPrinter>,
    IntegralPrinter: PrintUserValue_2<T>,
{
    let printer = <Domain as arbitrary_impl::GetPrinter<IntegralPrinter>>::get_printer(domain);
    <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
        &raw const printer,
        DomainBase::<Domain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
            domain as *const DomainBase<Domain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn print_value_string<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: *const basic_string<i8>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<
            basic_string<i8>,
            T,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >,
        basic_string<i8>,
        T,
        basic_string<i8>,
        ContainerDictionary<basic_string<i8>>,
        OptionalStringDictionaryEntry,
    >::get_printer_2(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    T,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                T,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
    );
    {
        rt::temp!(t, basic_string<i8>);
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                basic_string<i8>,
                T,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            basic_string<i8>,
            T,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >::get_value_2(
            t.p(),
            domain
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        T,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                    basic_string<i8>,
                    T,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
            corpus_value,
        );
        printer.print_user_value_string(t.live(), out, mode);
    }
}

pub unsafe fn print_value_list<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    T: Begin<W> + End_2<W>,
    *const V: PrintValue<W, (), (), (), ()>,
{
    let printer =
        <ContainerOfImplBase<Domain, U, V, T>>::get_printer(domain as *const ContainerOfImplBase<Domain, U, V, T>);
    ContainerPrinter::<Domain, V>::print_corpus_value::<T, W>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_list_2<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const list<T, allocator<T>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    *const V: PrintValue_2<T>,
{
    let printer = <ContainerOfImplBase<Domain, U, V, list<T, allocator<T>>>>::get_printer(
        domain as *const ContainerOfImplBase<Domain, U, V, list<T, allocator<T>>>,
    );
    ContainerPrinter::<Domain, V>::print_corpus_value_list::<T>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_flag(
    domain: *const BitFlagCombinationOfImpl,
    corpus_value: Flag,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = BitFlagCombinationOfImpl::get_printer(domain);
    IntegralPrinter::print_user_value_flag(
        &raw const printer,
        DomainBaseFlagBitFlagCombinationOfImpl::get_value(
            domain as *const DomainBaseFlagBitFlagCombinationOfImpl,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl<T: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    T: rt::Destroy,
    ElementOfImpl<T>: GetValue<T>,
{
    let mut printer = <ElementOfImpl<T>>::get_printer_2(domain);
    {
        rt::temp!(t, T);
        <ElementOfImpl<T> as GetValue<T>>::get_value(t.p(), domain, corpus_value);
        UnknownPrinter::print_user_value::<T>(&raw mut printer, t.live(), out, mode);
    }
}

pub unsafe fn print_value_element_of_impl_2<T: Copy, U: Copy>(
    domain: *const ElementOfImpl<T, U>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValue_3<T>,
    ElementOfImpl<T, U>: GetValue_2<ElementOfImplCorpusType, T>,
{
    let printer = ElementOfImpl::<T, U>::get_printer(domain);
    <IntegralPrinter as PrintUserValue_3<T>>::print_user_value(
        &raw const printer,
        <ElementOfImpl<T, U> as GetValue_2<ElementOfImplCorpusType, T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_3<T: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValue_2<T>,
{
    let printer = <ElementOfImpl<T>>::get_printer(domain);
    <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
        &raw const printer,
        <ElementOfImpl<T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_u8_vector_element_of_impl(
    domain: *const ElementOfImpl<VectorWasmType>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = <ElementOfImpl<VectorWasmType>>::get_printer_u8(domain);
    {
        rt::temp!(t, VectorWasmType);
        <ElementOfImpl<VectorWasmType>>::get_value_element_of_impl_corpus_type(t.p(), domain, corpus_value);
        printer.print_user_value_u8(t.live(), out, mode);
    }
}

pub unsafe fn print_value_element_of_impl_4<T: Copy, U: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ElementOfImpl<T>: element_of_impl::GetPrinter<U>,
    U: PrintUserValue<T>,
{
    let mut printer = <ElementOfImpl<T> as element_of_impl::GetPrinter<U>>::get_printer(domain);
    <U as PrintUserValue<T>>::print_user_value(
        &raw mut printer,
        &<ElementOfImpl<T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_generic_kind(
    domain: *const ElementOfImplGenericKind,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImplGenericKind::get_printer(domain);
    IntegralPrinter::print_user_value_generic_kind(
        &raw const printer,
        ElementOfImplGenericKind::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_wasm_opcode(
    domain: *const ElementOfImplWasmOpcode,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImplWasmOpcode::get_printer(domain);
    IntegralPrinter::print_user_value_wasm_opcode(
        &raw const printer,
        ElementOfImplWasmOpcode::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_4<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: in_grammar_impl::GetPrinter + domain_core::GetValue<basic_string<i8>, T, ()>,
{
    let printer = <Domain as in_grammar_impl::GetPrinter>::get_printer(domain);
    {
        rt::temp!(t, basic_string<i8>);
        <Domain as domain_core::GetValue<basic_string<i8>, T, ()>>::get_value(t.p(), domain, corpus_value);
        printer.print_user_value_string(t.live(), out, mode);
    }
}

pub unsafe fn print_value_5<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: map_impl::GetPrinter<U>,
    U: type_support::PrintCorpusValue<T, V>,
{
    let printer = <Domain as map_impl::GetPrinter<U>>::get_printer(domain);
    <U as type_support::PrintCorpusValue<T, V>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_arbitrary_json_primitive_closure(
    domain: *const MapImplStringBasicString,
    corpus_value: *const tuple<basic_string<i8>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplStringBasicString::get_printer(domain);
    MappedPrinterStringBasicString::print_corpus_value_string(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_map_impl<T: Copy, U: Copy, V: Copy, W: Copy>(
    domain: *const MapImpl<T, U, V, W>,
    corpus_value: *const tuple<W>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    MappedPrinterPrintCorpusValueClosure_2<T, U, tuple<W>>: ApplyIndex_9<V>,
    MappedPrinterPrintCorpusValueClosure<T, U, tuple<W>>: ApplyIndex_10,
{
    let printer = <MapImpl<T, U, V, W>>::get_printer(domain);
    MappedPrinter::<T, U>::print_corpus_value::<W, V>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_tuple_variant<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: map_impl::GetPrinter<VariantPrinter<U, V>>,
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<U, V, T>>:
        Call<*const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<U, V, T>)>, (), ()>,
    T: Index,
{
    let printer = <Domain as map_impl::GetPrinter<VariantPrinter<U, V>>>::get_printer(domain);
    VariantPrinter::<U, V>::print_corpus_value_tuple_variant::<T>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_arbitrary_float32_closure(
    domain: *const ReversibleMapImplArbitraryFloat32Closure,
    corpus_value: *const tuple<u32>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImplArbitraryFloat32Closure::get_printer(domain);
    MappedPrinterU32::print_corpus_value_u32(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_arbitrary_simd_closure(
    domain: *const ReversibleMapImplArbitrarySimdClosure,
    corpus_value: *const TupleI32Array,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImplArbitrarySimdClosure::get_printer(domain);
    MappedPrinter::<ArbitrarySimdClosure, AggregateOfImplI32ArbitraryImplI32>::print_corpus_value_i32_array_tuple(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_vector_sequence_container_of_impl<T: Copy, U: Copy>(
    domain: *const SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        U,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >,
    corpus_value: *const vector<T, allocator<T>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    U: arbitrary_impl::GetPrinter<IntegralPrinter>,
    IntegralPrinter: PrintUserValue_2<T>,
{
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            U,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
        U,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >::get_printer(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    U,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
                U,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
    );
    ContainerPrinter::<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            U,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        U,
    >::print_corpus_value_vector(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_u8_vector_sequence_container_of_impl<T: Copy, U: Copy, V: Copy, W: Copy>(
    domain: *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
    corpus_value: *const U,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
        container_of_impl::GetValue<VectorWasmType, U>,
{
    let printer = ContainerOfImplBase::<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>::get_printer_2(domain as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>);
    {
        rt::temp!(t, VectorWasmType);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W> as container_of_impl::GetValue<VectorWasmType, U>>::get_value(t.p(), domain as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>, corpus_value);
        printer.print_user_value_u8(t.live(), out, mode);
    }
}

impl<T: Copy> PrintValue<CopyableAny, (), (), (), ()> for *const Domain<T> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value::<Domain<T>, CopyableAny, GenericPrinter, (), (), (), ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<CopyableAny, (), (), (), ()> for *const IndirectDomain {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value::<IndirectDomain, CopyableAny, GenericPrinter, (), (), (), ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<CopyableAny, (), (), (), ()> for *const OwningDomain {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value::<OwningDomain, CopyableAny, GenericPrinter, (), (), (), ()>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    PrintValue<T, Z, T2, T2_2, T2_3> for *const AggregateOfImpl_3<U, N, V, W, X, Y, T>
where
    AggregateOfImpl_3<U, N, V, W, X, Y, T>:
        GetPrinter<AggregatePrinter_4<AggregateOfImpl_3<U, N, V, W, X, Y, T>, V, W, X, Y>>,
    AggregatePrinter_4<AggregateOfImpl_3<U, N, V, W, X, Y, T>, V, W, X, Y>: PrintCorpusValue<T, Z, T2, T2_2, T2_3>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const T, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            AggregateOfImpl_3<U, N, V, W, X, Y, T>,
            T,
            AggregatePrinter_4<AggregateOfImpl_3<U, N, V, W, X, Y, T>, V, W, X, Y>,
            Z,
            T2,
            T2_2,
            T2_3,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<array<u8, 16>, (), (), (), ()> for *const AggregateOfImplU8InRangeImpl {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) {
        print_value::<AggregateOfImplU8InRangeImpl, array<u8, 16>, AggregatePrinterU8InRangeImpl, (), (), (), ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> PrintValue<tuple_2<T, U>, (), (), (), ()>
    for *const AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>
where
    AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>:
        GetPrinter<AggregatePrinter<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>, W, X>>,
    AggregatePrinter<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>, W, X>:
        PrintFormattedAggregateValue<tuple_2<T, U>, (), (), (), ()>,
    FunctionRef_13: New<
            *mut AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>,
                W,
                X,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>,
                W,
                X,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple_2<T, U>, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>,
            tuple_2<T, U>,
            AggregatePrinter<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, W, X, T, U>, W, X>,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: i32, X: Copy, Y: Copy, Z: Copy>
    PrintValue<tuple_3<T, U, V>, (), (), (), ()> for *const AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>
where
    AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>:
        GetPrinter<AggregatePrinter_3<AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>, X, Y, Z>>,
    AggregatePrinter_3<AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>, X, Y, Z>:
        PrintCorpusValue<tuple_3<T, U, V>, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple_3<T, U, V>, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>,
            tuple_3<T, U, V>,
            AggregatePrinter_3<AggregateOfImpl_4<W, N, X, Y, Z, T, U, V>, X, Y, Z>,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy> PrintValue<tuple<T>, (), (), (), ()>
    for *const AggregateOfImpl_2<U, N, V, T>
where
    AggregateOfImpl_2<U, N, V, T>: GetPrinter<AggregatePrinter_2<AggregateOfImpl_2<U, N, V, T>, V>>,
    AggregatePrinter_2<AggregateOfImpl_2<U, N, V, T>, V>: PrintFormattedAggregateValue<tuple<T>, (), (), (), ()>,
    FunctionRef_13: New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<U, N, V, T>, V>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<U, N, V, T>, V>,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<T>, out: FormatRawSink, mode: PrintMode) {
        print_value::<
            AggregateOfImpl_2<U, N, V, T>,
            tuple<T>,
            AggregatePrinter_2<AggregateOfImpl_2<U, N, V, T>, V>,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, (), (), (), ()>
    for *const AggregateOfImplWasmOpcodeSimd128
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            AggregateOfImplWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            AggregatePrinterU8ArrayAggregateOfImpl,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), ()>
    for *const AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            AggregatePrinterI32ElementOfImplOneOfImpl,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, (), (), (), ()>
    for *const AggregateOfImplEdgeSpec
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            AggregateOfImplEdgeSpec,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            AggregatePrinter_5,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>, (), (), (), ()>
    for *const AggregateOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            AggregateOfImplConstructorOfClosure,
            tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
            AggregatePrinterConstructorOfClosure,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> PrintValue<tuple_2<list<T, allocator<T>>, U>, (), (), (), ()>
    for *const AggregateOfImpl<
        V,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
        Y,
        list<T, allocator<T>>,
        U,
    >
where
    AggregateOfImpl<
        V,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
        Y,
        list<T, allocator<T>>,
        U,
    >: GetPrinter<
        AggregatePrinter<
            AggregateOfImpl<
                V,
                { RequireCustomCorpusType::Yes as i32 },
                SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                Y,
                list<T, allocator<T>>,
                U,
            >,
            SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
            Y,
        >,
    >,
    AggregatePrinter<
        AggregateOfImpl<
            V,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
            Y,
            list<T, allocator<T>>,
            U,
        >,
        SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
        Y,
    >: PrintFormattedAggregateValue<tuple_2<list<T, allocator<T>>, U>, (), (), (), ()>,
    FunctionRef_13: New<
            *mut AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    V,
                    { RequireCustomCorpusType::Yes as i32 },
                    SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                    Y,
                    list<T, allocator<T>>,
                    U,
                >,
                SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                Y,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    V,
                    { RequireCustomCorpusType::Yes as i32 },
                    SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                    Y,
                    list<T, allocator<T>>,
                    U,
                >,
                SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                Y,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple_2<list<T, allocator<T>>, U>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value::<
            AggregateOfImpl<
                V,
                { RequireCustomCorpusType::Yes as i32 },
                SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                Y,
                list<T, allocator<T>>,
                U,
            >,
            tuple_2<list<T, allocator<T>>, U>,
            AggregatePrinter<
                AggregateOfImpl<
                    V,
                    { RequireCustomCorpusType::Yes as i32 },
                    SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                    Y,
                    list<T, allocator<T>>,
                    U,
                >,
                SequenceContainerOfImpl<vector<W, allocator<W>>, X, list<T, allocator<T>>>,
                Y,
            >,
            (),
            (),
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue<CopyableAny, (), (), (), ()> for *const FilterImpl<T> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value::<FilterImpl<T>, CopyableAny, GenericPrinter, (), (), (), ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple_2<ElementOfImplCorpusType, u8>, (), (), (), ()> for *const AggregateOfImplDriverActionKind {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple_2<ElementOfImplCorpusType, u8>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_aggregate_of_impl::<
            DriverActionSpec,
            ElementOfImpl<DriverActionKind>,
            ArbitraryImpl<u8>,
            ElementOfImplCorpusType,
            u8,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple_2<u8, ElementOfImplCorpusType>, (), (), (), ()> for *const AggregateOfImplU8ArbitraryImpl {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple_2<u8, ElementOfImplCorpusType>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_aggregate_of_impl::<EdgeSpec, ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>, u8, ElementOfImplCorpusType>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue_2<bool> for *const ArbitraryImplBool {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: bool, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<ArbitraryImplBool, bool, IntegralPrinter, VectorBoolAllocator>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue_2<i8> for *const T
where
    T: arbitrary_impl::GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<T, i8, IntegralPrinter, VectorI8Allocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<f64> for *const ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: f64, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<ArbitraryImplF64, f64, FloatingPrinter, VectorF64Allocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<i32> for *const ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) {
        print_value_3::<ArbitraryImpl<i32>, i32>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue_2<u8> for *const T
where
    T: arbitrary_impl::GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) {
        print_value_3::<T, u8>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue_2<u32> for *const T
where
    T: arbitrary_impl::GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) {
        print_value_3::<T, u32>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<u16> for *const ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: u16, out: FormatRawSink, mode: PrintMode) {
        print_value_3::<ArbitraryImpl<u16>, u16>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<i32> for *const InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) {
        print_value_3::<InRangeImpl<i32>, i32>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<basic_string<i8>, (), (), (), ()> for *const ArbitraryImplString {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const basic_string<i8>, out: FormatRawSink, mode: PrintMode) {
        print_value_string::<ArbitraryImplString, ArbitraryImpl<i8>>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<basic_string<i8>, (), (), (), ()> for *const SequenceContainerOfImplI8ArbitraryImpl {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const basic_string<i8>, out: FormatRawSink, mode: PrintMode) {
        print_value_string::<SequenceContainerOfImplI8ArbitraryImpl, ArbitraryImpl<i8>>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<basic_string<i8>, (), (), (), ()> for *const SequenceContainerOfImplI8InRangeImpl {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const basic_string<i8>, out: FormatRawSink, mode: PrintMode) {
        print_value_string::<SequenceContainerOfImplI8InRangeImpl, InRangeImpl<i8>>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListString, (), (), (), ()>
    for *const AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ListString, out: FormatRawSink, mode: PrintMode) {
        print_value_list::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            ListString,
            MapValueString,
            AggregateOfImplStringArbitraryImplStringPair,
            TupleCopyableAnyStringBasicString,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue<ListCopyableAny, (), (), (), ()>
    for *const SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ListCopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value_list::<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            ListCopyableAny,
            vector<T, allocator<T>>,
            Domain<T>,
            CopyableAny,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy> PrintValue<list<tuple<T>, allocator<tuple<T>>>, (), (), (), ()>
    for *const SequenceContainerOfImpl<
        VectorU16Allocator,
        MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
        list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MappedPrinter<ArbitraryBytesClosure<u16>, U>: type_support::PrintCorpusValue<tuple<T>, ()>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<tuple<T>, allocator<tuple<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list::<
            SequenceContainerOfImpl<
                VectorU16Allocator,
                MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
                list<tuple<T>, allocator<tuple<T>>>,
            >,
            list<tuple<T>, allocator<tuple<T>>>,
            VectorU16Allocator,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
            tuple<T>,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    PrintValue<list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, (), (), (), ()>
    for *const SequenceContainerOfImpl<
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    *const AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>:
        PrintValue<tuple_2<T, U>, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list::<
            SequenceContainerOfImpl<
                vector<V, allocator<V>>,
                AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
                list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            >,
            list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            tuple_2<T, U>,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListU8TupleListTupleAllocator, (), (), (), ()> for *const SequenceContainerOfImplSourceModuleSpec {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const ListU8TupleListTupleAllocator,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list::<
            SequenceContainerOfImplSourceModuleSpec,
            ListU8TupleListTupleAllocator,
            VectorSourceModuleSpecAllocator,
            AggregateOfImplEdgeSpec,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, (), (), (), ()>
    for *const SequenceContainerOfImplStmtSpec
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list::<
            SequenceContainerOfImplStmtSpec,
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            VectorStmtSpecAllocator,
            AggregateOfImplWrapperKind,
            TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListTuple, (), (), (), ()> for *const SequenceContainerOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ListTuple, out: FormatRawSink, mode: PrintMode) {
        print_value_list::<
            SequenceContainerOfImplRecursionGroup,
            ListTuple,
            VectorRecursionGroupAllocator,
            OneOfImplRecursionGroup,
            VariantTupleListTupleVariantTupleListTuple,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListVariant, (), (), (), ()> for *const SequenceContainerOfImplConstructorOfClosureSubType {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ListVariant, out: FormatRawSink, mode: PrintMode) {
        print_value_list::<
            SequenceContainerOfImplConstructorOfClosureSubType,
            ListVariant,
            VectorSubTypeAllocator,
            MapImplU32,
            TupleBoolElementOfImplCorpusType,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListElementOfImplCorpusTypeTupleVariantTupleAllocator, (), (), (), ()>
    for *const SequenceContainerOfImplConstructorOfClosureValType
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list::<
            SequenceContainerOfImplConstructorOfClosureValType,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            VectorValTypeAllocator,
            MapImplNumTypeVariant,
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ListI32Allocator, (), (), (), ()> for *const AssociativeContainerOfImplI32 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ListI32Allocator, out: FormatRawSink, mode: PrintMode) {
        print_value_list_2::<AssociativeContainerOfImplI32, i32, SetI32Allocator, InRangeImpl<i32>>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue<ListElementOfImplCorpusTypeAllocator, (), (), (), ()>
    for *const SequenceContainerOfImplSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const ListElementOfImplCorpusTypeAllocator,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_list_2::<
            SequenceContainerOfImplSyntheticModuleKind,
            ElementOfImplCorpusType,
            VectorSyntheticModuleKindAllocator,
            ElementOfImpl<SyntheticModuleKind>,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<Flag> for *const BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: Flag, out: FormatRawSink, mode: PrintMode) {
        print_value_flag(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<Value> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl::<Value>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl::<VectorU16Allocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<bool, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_2::<bool, VectorBoolAllocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<i8> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_2::<i8, VectorI8Allocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<i32> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<i32>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<u32> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<u32>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<DefaultExportKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<DefaultExportKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<DriverActionKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<DriverActionKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<EdgeKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<EdgeKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<OpKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<OpKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<SyntheticModuleKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<ThenSettleKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<ThenSettleKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<WrapperKind> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<WrapperKind>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<Nullability> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_3::<Nullability>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<VectorWasmType> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_u8_vector_element_of_impl(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImplSharedFlag {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_4::<StrongAlias<SharedFlagTag, bool>, UnknownPrinter>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<FuzzExtMulPairwiseTree> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_4::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImpl<ValueType> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_element_of_impl_4::<ValueType, AutodetectAggregatePrinter>(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImplGenericKind {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_generic_kind(domain, corpus_value, out, mode)
    }
}

impl PrintValue_2<ElementOfImplCorpusType> for *const ElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) {
        print_value_wasm_opcode(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VectorRegexpDFAEdgeAllocator, (), (), (), ()> for *const InRegexpImpl {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VectorRegexpDFAEdgeAllocator,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_4::<InRegexpImpl, VectorRegexpDFAEdgeAllocator>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<ASTNode, (), (), (), ()> for *const InGrammarImpl {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const ASTNode, out: FormatRawSink, mode: PrintMode) {
        print_value_4::<InGrammarImpl, ASTNode>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple<bool>, (), (), (), ()> for *const MapImplBool {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<bool>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<MapImplBool, tuple<bool>, MappedPrinterBool, VectorBoolAllocator>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue<tuple<f64>, (), (), (), ()> for *const MapImplF64 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<f64>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<MapImplF64, tuple<f64>, MappedPrinterF64, VectorF64Allocator>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy> PrintValue<tuple<T>, (), (), (), ()>
    for *const MapImpl<ArbitraryBytesClosure<U>, V, U, T, vector<U, allocator<U>>>
where
    MappedPrinter<ArbitraryBytesClosure<U>, V>: type_support::PrintCorpusValue<tuple<T>, ()>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<T>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<
            MapImpl<ArbitraryBytesClosure<U>, V, U, T, vector<U, allocator<U>>>,
            tuple<T>,
            MappedPrinter<ArbitraryBytesClosure<U>, V>,
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple<i32>, (), (), (), ()> for *const MapImplI32 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<i32>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<MapImplI32, tuple<i32>, MappedPrinterI32, ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<TupleElementOfImplCorpusTypeU8U8, (), (), (), ()> for *const MapImplU8 {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<MapImplU8, TupleElementOfImplCorpusTypeU8U8, MappedPrinterU8, ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> PrintValue<tuple_3<T, U, V>, (), (), (), ()>
    for *const MapImplConstructorOfClosure<W, X, Y, Z, T, U, V>
where
    MappedPrinterConstructorOfClosure<ConstructorOfClosure<Z, W, X, Y>, W, X, Y>:
        type_support::PrintCorpusValue<tuple_3<T, U, V>, ()>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple_3<T, U, V>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<
            MapImplConstructorOfClosure<W, X, Y, Z, T, U, V>,
            tuple_3<T, U, V>,
            MappedPrinterConstructorOfClosure<ConstructorOfClosure<Z, W, X, Y>, W, X, Y>,
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> PrintValue<tuple<T>, X, (), (), ()>
    for *const MapImpl<Option<unsafe fn(*mut U, *const V)>, W, U, T>
where
    MappedPrinter<Option<unsafe fn(*mut U, *const V)>, W>: type_support::PrintCorpusValue<tuple<T>, X>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<T>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<
            MapImpl<Option<unsafe fn(*mut U, *const V)>, W, U, T>,
            tuple<T>,
            MappedPrinter<Option<unsafe fn(*mut U, *const V)>, W>,
            X,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantCopyableAny, (), (), (), ()> for *const OneOfImplValue {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VariantCopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<OneOfImplValue, VariantCopyableAny, VariantPrinterValueValue, ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    PrintValue<variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>, (), (), (), ()>
    for *const OneOfImplMapImpl<X, Y, Z, T2, T, U, V, W>
where
    SwitchClosure<
        3,
        VariantPrinterPrintCorpusValueClosureTuple<
            X,
            Y,
            Z,
            variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
        >,
    >: Call_2<
        *const Option<
            unsafe fn(
                *mut VariantPrinterPrintCorpusValueClosureTuple<
                    X,
                    Y,
                    Z,
                    variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
                >,
            ),
        >,
    >,
    variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>: Index,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<
            OneOfImplMapImpl<X, Y, Z, T2, T, U, V, W>,
            variant<T, U, V, __copy_assignment<__traits_2<T, U, V>, W>>,
            VariantPrinter_3<X, Y, Z>,
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantTupleListTupleVariantTupleListTuple, (), (), (), ()> for *const OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VariantTupleListTupleVariantTupleListTuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<
            OneOfImplRecursionGroup,
            VariantTupleListTupleVariantTupleListTuple,
            VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType>,
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> PrintValue<variant_2<T, U, V>, (), (), (), ()>
    for *const OneOfImpl<W, X, Y, variant_2<T, U, V>>
where
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<W, X, variant_2<T, U, V>>>:
        Call<*const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, X, variant_2<T, U, V>>)>, (), ()>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const variant_2<T, U, V>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<OneOfImpl<W, X, Y, variant_2<T, U, V>>, variant_2<T, U, V>, VariantPrinter<W, X>, ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue<VariantI8U8, (), (), (), ()> for *const OneOfImplU8 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VariantI8U8, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<OneOfImplU8, VariantI8U8, VariantPrinterU8, ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantI8U16, (), (), (), ()> for *const OneOfImplU16 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VariantI8U16, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<OneOfImplU16, VariantI8U16, VariantPrinterU16, ()>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantU32ElementOfImplCorpusType, (), (), (), ()> for *const VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VariantU32ElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<VariantOfImplGenericKind, VariantU32ElementOfImplCorpusType, VariantPrinterGenericKind, ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintValue<VariantTupleVariantTupleVariantTupleListTuple, (), (), (), ()> for *const VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VariantTupleVariantTupleVariantTupleListTuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<
            VariantOfImplFunctionType,
            VariantTupleVariantTupleVariantTupleListTuple,
            VariantPrinterFunctionType,
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple<basic_string<i8>>, (), (), (), ()> for *const MapImplStringBasicString {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple<basic_string<i8>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_arbitrary_json_primitive_closure(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple<VariantFlag>, (), (), (), ()> for *const MapImplFlag {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<VariantFlag>, out: FormatRawSink, mode: PrintMode) {
        print_value_map_impl::<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy, U: Copy> PrintValue<tuple<T>, (), (), (), ()>
    for *const MapImpl<ConstructorOfClosureValType<U>, U, ValType, T>
where
    MappedPrinterPrintCorpusValueClosure_2<ConstructorOfClosureValType<U>, U, tuple<T>>: ApplyIndex_9<ValType>,
    MappedPrinterPrintCorpusValueClosure<ConstructorOfClosureValType<U>, U, tuple<T>>: ApplyIndex_10,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<T>, out: FormatRawSink, mode: PrintMode) {
        print_value_map_impl::<ConstructorOfClosureValType<U>, U, ValType, T>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantElementOfImplCorpusTypeTupleTuple, (), (), (), ()> for *const OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VariantElementOfImplCorpusTypeTupleTuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_tuple_variant::<
            OneOfImplConstructorOfClosure,
            VariantElementOfImplCorpusTypeTupleTuple,
            MapImplNumTypeVariant,
            MapImplNumType,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VariantElementOfImplCorpusTypeVariantTuple, (), (), (), ()> for *const VariantOfImplNumType {
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const VariantElementOfImplCorpusTypeVariantTuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_tuple_variant::<
            VariantOfImplNumType,
            VariantElementOfImplCorpusTypeVariantTuple,
            AggregateOfImplValueType,
            MapImplNullability,
        >(domain, corpus_value, out, mode)
    }
}

impl PrintValue<tuple<u32>, (), (), (), ()> for *const ReversibleMapImplArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple<u32>, out: FormatRawSink, mode: PrintMode) {
        print_value_arbitrary_float32_closure(domain, corpus_value, out, mode)
    }
}

impl PrintValue<TupleI32Array, (), (), (), ()> for *const ReversibleMapImplArbitrarySimdClosure {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const TupleI32Array, out: FormatRawSink, mode: PrintMode) {
        print_value_arbitrary_simd_closure(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VectorI32Allocator, (), (), (), ()> for *const SequenceContainerOfImplI32 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VectorI32Allocator, out: FormatRawSink, mode: PrintMode) {
        print_value_vector_sequence_container_of_impl::<i32, InRangeImpl<i32>>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VectorU16Allocator, (), (), (), ()> for *const SequenceContainerOfImplU16 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VectorU16Allocator, out: FormatRawSink, mode: PrintMode) {
        print_value_vector_sequence_container_of_impl::<u16, ArbitraryImpl<u16>>(domain, corpus_value, out, mode)
    }
}

impl PrintValue<VectorWasmType, (), (), (), ()> for *const SequenceContainerOfImplU8 {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const VectorWasmType, out: FormatRawSink, mode: PrintMode) {
        print_value_u8_vector_sequence_container_of_impl::<
            ArbitraryImpl<u8>,
            VectorWasmType,
            ContainerDictionary<VectorWasmType>,
            OptionalU8VectorDictionaryEntry,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy> PrintValue<list<tuple<T>, allocator<tuple<T>>>, (), (), (), ()>
    for *const SequenceContainerOfImpl<
        VectorWasmType,
        MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
        list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MapImplGetValueClosure<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>: Call_5<u8, (), ()>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<tuple<T>, allocator<tuple<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_u8_vector_sequence_container_of_impl::<
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
            list<tuple<T>, allocator<tuple<T>>>,
            bool,
            optional<bool>,
        >(domain, corpus_value, out, mode)
    }
}
