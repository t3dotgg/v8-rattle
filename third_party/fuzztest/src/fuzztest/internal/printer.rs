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
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::absl::numeric::int128::Uint128;
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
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
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleEdgeSpecSequenceContainerOfImpl, TupleElementOfImplArbitraryImpl,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32, TupleFlagVariant, TupleGenericKind,
    TupleI32ArbitraryImplI32, TupleI32I32U8, TupleI32InRangeImpl, TupleI8Variant, TupleInRangeImpl, TupleList,
    TupleListList, TupleOneOfImpl, TupleSequenceContainerOfImpl, TupleSimd128DomainDomain, TupleThenSettleKind,
    TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleVector, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWrapperKind,
    tuple, tuple_1, tuple_13, tuple_16, tuple_1_3, tuple_1_4, tuple_1_5, tuple_2_2, tuple_4,
};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, VariantElementOfImplCorpusType, VariantVariant,
    __copy_constructor, __traits, __traits_3, __traits_4, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleConstructorOfClosure, TupleConstructorOfClosureOneOfImpl, TupleCopyableAny,
    TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl, TupleFlagBitFlagCombinationOfImpl,
    TupleFnMapImpl, TupleI32SetAssociativeContainerOfImpl, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl,
    TupleI8, TupleI8InRangeImpl, TupleNumTypeAggregateOfImpl, TupleNumTypeVariant, TupleRecursionGroup,
    TupleSimd128Domain, TupleStringArbitraryImplString, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringMap, TupleSubTypeSequenceContainerOfImpl,
    TupleU32ArbitraryImpl, TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType, TupleValueDomain,
    TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcodeElementOfImplFloat32,
};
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
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure_2};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, NumType, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureValType, IndirectDomain,
    OwningDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, domain_base, domain_type_erasure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplConstructorOfClosure,
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32,
    AggregateOfImplFn, AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32Set,
    AggregateOfImplI32Vector, AggregateOfImplOpKind, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplStringStringBasicString, AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU8,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, BindAggregate, Get, GetElementOfImpl,
    RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, GetValue, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFlag, GetValueElementOfImplCorpusType, PrintUserValue, PrintUserValueI32, PrintUserValueI8,
    PrintUserValueString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    PrintFormattedAggregateValue, PrintValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    Call, MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplF64, MapImplFlag, MapImplI32, MapImplI32InRangeImpl,
    MapImplI8InRangeImpl, MapImplI8InRangeImpl_2, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag,
    MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{Index, OneOfImpl, OneOfImplMapImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values, CallWith3Values, CallWith3Values_2, CallWithUsize, SwitchClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosureNo,
    AggregatePrinterPrintCorpusValueClosureNo_2, AggregatePrinterPrintCorpusValueClosure_2,
    AggregatePrinterPrintFormattedAggregateValueClosure, AutodetectAggregatePrinter, ContainerPrinter, FloatingPrinter,
    IntegralPrinter, MappedPrinter, MappedPrinterConstructorOfClosure, MappedPrinterExtMulPairwiseTreeClosure,
    MappedPrinterFn, StringPrinter, UnknownPrinter, VariantPrinter, VariantPrinterPrintCorpusValueClosure,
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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::HumanReadable as i32 || number > Self::SourceCode as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

pub trait PrintCorpusValue<T, U, V, W, X, const N: usize>: Sized {
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

pub trait GetPrinter_5<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

pub trait GetPrinter_4: Sized {
    unsafe fn get_printer(this: *const Self) -> StringPrinter;
}

pub trait GetPrinter_2<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

pub trait GetPrinter_3<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<T>;
}

/// Invokes PrintCorpusValue or PrintUserValue from the domain's type printer,
/// depending on what's available. It will automatically call GetValue if needed
/// for the PrintUserValue call.
pub unsafe fn print_value_2<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: domain_type_erasure::GetPrinter<U>,
    U: PrintCorpusValue<T, V, W, X, Y, N>,
{
    let printer = <Domain as domain_type_erasure::GetPrinter<U>>::get_printer(domain);
    <U as PrintCorpusValue<T, V, W, X, Y, N>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_tuple_3<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: *const AggregateOfImpl1<T, N, U, V, W>,
    corpus_value: *const V,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl1<T, N, U, V, W>: domain_type_erasure::GetPrinter_3<W>,
    *const V: BindAggregate<tuple_1<*const X>>,
    *const U: PrintValue<X, (), (), (), (), 0>,
    *const W: Get<U>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>,
        >,
{
    let printer = <AggregateOfImpl1<T, N, U, V, W> as domain_type_erasure::GetPrinter_3<W>>::get_printer(domain);
    AggregatePrinter::<AggregateOfImpl1<T, N, U, V, W>, W>::print_corpus_value_3::<X>(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_tuple_2<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    domain: *const AggregateOfImpl<T, N, U, V, W, X>,
    corpus_value: *const W,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl<T, N, U, V, W, X>: domain_type_erasure::GetPrinter_2<X>,
    *const W: BindAggregate<tuple_2_2<*const Y, *const Z>>,
    *const U: PrintValue<*const Y, (), (), (), (), 0>,
    *const X: GetElementOfImpl<U, 0, U, V> + GetElementOfImpl<V, 1, U, V>,
    *const V: PrintValue<Z, (), (), (), (), 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>,
            AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>,
        >,
{
    let printer = <AggregateOfImpl<T, N, U, V, W, X> as domain_type_erasure::GetPrinter_2<X>>::get_printer(domain);
    AggregatePrinter::<AggregateOfImpl<T, N, U, V, W, X>, X>::print_corpus_value_3::<Y, Z>(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_tuple_wasm_opcode(
    domain: *const AggregateOfImplFloat32,
    corpus_value: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImplFloat32::get_printer(domain);
    AggregatePrinter::<AggregateOfImplFloat32, TupleWasmOpcodeElementOfImplWasmOpcode>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_tuple_wasm_opcode_2(
    domain: *const AggregateOfImplWasmOpcode,
    corpus_value: *const TupleElementOfImplCorpusTypeCopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = AggregateOfImplWasmOpcode::get_printer(domain);
    AggregatePrinter::<AggregateOfImplWasmOpcode, TupleWasmOpcodeElementOfImplFloat32>::print_corpus_value_wasm_opcode(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_tuple<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>> + GetValue<T, V, ()>,
    FormatArgImpl: Init<V>,
{
    let printer = <Domain as domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>>>::get_printer(domain);
    AggregatePrinter::<Domain, U>::print_corpus_value_2::<T, V>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_tuple_list<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    V: rt::Destroy,
    Domain: domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>> + aggregate_of_impl::GetValue<V, *const T, ()>,
    FormatArgImpl: Init<V>,
{
    let printer = <Domain as domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>>>::get_printer(domain);
    AggregatePrinter::<Domain, U>::print_corpus_value_list::<T, V>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_5<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter<U>,
    U: PrintUserValueI8<T>,
{
    let printer = <Domain as GetPrinter<U>>::get_printer(domain);
    <U as PrintUserValueI8<T>>::print_user_value(
        &raw const printer,
        DomainBase::get_value(domain as *const DomainBase<Domain, T, T, V, V>, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter<IntegralPrinter>,
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = <Domain as GetPrinter<IntegralPrinter>>::get_printer(domain);
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
        &raw const printer,
        DomainBase::get_value(
            domain as *const DomainBase<Domain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn print_value_6<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    U: rt::Destroy,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>: domain_base::GetValue<U, T>,
    StringPrinter: PrintUserValueString<U>,
{
    let printer = ContainerOfImplBase::get_printer_2(
        domain as *const ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>,
    );
    {
        rt::temp!(t, U);
        <ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X> as domain_base::GetValue<U, T>>::get_value(t.p(), domain as *const ContainerOfImplBase<SequenceContainerOfImpl<U, V, T, W, X>, U, V, T, W, X>, corpus_value);
        <StringPrinter as PrintUserValueString<U>>::print_user_value(printer, t.live(), out, mode);
    }
}

pub unsafe fn print_value_3<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ContainerPrinter<Domain, V>: PrintCorpusValueWithVal<T>,
{
    let printer = ContainerOfImplBase::get_printer(domain as *const ContainerOfImplBase<Domain, U, V, T, W, X>);
    <ContainerPrinter<Domain, V> as PrintCorpusValueWithVal<T>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_list<Domain: Copy, T: Copy, U: Copy, V: Copy>(
    domain: *const Domain,
    corpus_value: *const list<T, allocator<T>>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    *const V: PrintValue<T, (), (), (), (), 0>,
{
    let printer =
        ContainerOfImplBase::get_printer(domain as *const ContainerOfImplBase<Domain, U, V, list<T, allocator<T>>>);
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
        DomainBaseFlag::get_value(domain as *const DomainBaseFlag, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_element_of_impl_3<T: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    T: rt::Destroy,
    ElementOfImpl<T>: aggregate_of_impl::GetValue<T, ElementOfImplCorpusType, ()>,
{
    let mut printer = ElementOfImpl::get_printer_2(domain);
    {
        rt::temp!(t, T);
        <ElementOfImpl<T> as aggregate_of_impl::GetValue<T, ElementOfImplCorpusType, ()>>::get_value(
            t.p(),
            domain,
            corpus_value,
        );
        UnknownPrinter::print_user_value::<T>(&raw mut printer, t.live(), out, mode);
    }
}

pub unsafe fn print_value_element_of_impl_corpus_type_element_of_impl_4<T: Copy, U: Copy>(
    domain: *const ElementOfImpl<T, U>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI8<T>,
    ElementOfImpl<T, U>: GetValueElementOfImplCorpusType<ElementOfImplCorpusType, T>,
{
    let printer = ElementOfImpl::get_printer(domain);
    <IntegralPrinter as PrintUserValueI8<T>>::print_user_value(
        &raw const printer,
        <ElementOfImpl<T, U> as GetValueElementOfImplCorpusType<ElementOfImplCorpusType, T>>::get_value(
            domain,
            corpus_value,
        ),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_element_of_impl<T: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = ElementOfImpl::get_printer(domain);
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
        &raw const printer,
        <ElementOfImpl<T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_7<Domain: Copy, T: Copy, U: Copy>(
    domain: *const Domain,
    corpus_value: T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    U: rt::Destroy,
    Domain: GetPrinter_4 + aggregate_of_impl::GetValue<U, T, ()>,
    StringPrinter: PrintUserValueString<U>,
{
    let printer = <Domain as GetPrinter_4>::get_printer(domain);
    {
        rt::temp!(t, U);
        <Domain as aggregate_of_impl::GetValue<U, T, ()>>::get_value(t.p(), domain, corpus_value);
        <StringPrinter as PrintUserValueString<U>>::print_user_value(printer, t.live(), out, mode);
    }
}

pub unsafe fn print_value_element_of_impl_corpus_type_u32(
    domain: *const ElementOfImpl<u32>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ElementOfImpl::get_printer(domain);
    IntegralPrinter::print_user_value::<_, Uint128>(
        &raw const printer,
        <ElementOfImpl<u32>>::get_value_u32(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_element_of_impl_2<T: Copy, U: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ElementOfImpl<T>: GetPrinter_5<U>,
    U: PrintUserValue<T>,
{
    let mut printer = <ElementOfImpl<T> as GetPrinter_5<U>>::get_printer(domain);
    <U as PrintUserValue<T>>::print_user_value(
        &raw mut printer,
        &<ElementOfImpl<T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_generic_kind(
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

pub unsafe fn print_value_element_of_impl_corpus_type_wasm_opcode(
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

pub unsafe fn print_value_4<Domain: Copy, T: Copy, U: Copy, const N: usize, V: Copy, W: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter_2<U>,
    U: PrintCorpusValueCopyableAny<T, N, V, W>,
{
    let printer = <Domain as GetPrinter_2<U>>::get_printer(domain);
    <U as PrintCorpusValueCopyableAny<T, N, V, W>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_string(
    domain: *const MapImplStringBasicString,
    corpus_value: *const TupleStringBasicStringI8,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplStringBasicString::get_printer(domain);
    MappedPrinter::<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString>::print_corpus_value_string(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_flag_variant(
    domain: *const MapImplFlag,
    corpus_value: *const TupleFlagVariant,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplFlag::get_printer(domain);
    MappedPrinter::<ArbitraryFlagsClosure_2, TupleOneOfImpl<OneOfImplFlag>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_i8_tuple<T: Copy>(
    domain: *const MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >,
    corpus_value: *const TupleI8,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ArbitraryBytesClosure<T>: Call<i8, T>,
    IntegralPrinter: PrintUserValueI32<T>,
{
    let printer = MapImpl::get_printer(domain);
    MappedPrinter::<ArbitraryBytesClosure<T>, TupleInRangeImpl<InRangeImpl<i8>>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_i8_variant(
    domain: *const MapImplI8InRangeImpl,
    corpus_value: *const TupleI8Variant,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplI8InRangeImpl::get_printer(domain);
    MappedPrinter::<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_i8_variant_2(
    domain: *const MapImplI8InRangeImpl_2,
    corpus_value: *const TupleI8Variant,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplI8InRangeImpl_2::get_printer(domain);
    MappedPrinter::<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_i32_tuple_arbitrary_binop_structure_closure(
    domain: *const MapImplI32,
    corpus_value: *const tuple_1_3,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplI32::get_printer(domain);
    MappedPrinter::<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_tuple_ext_mul_pairwise_tree_closure(
    domain: *const MapImplWasmOpcode,
    corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplWasmOpcode::get_printer(domain);
    MappedPrinterExtMulPairwiseTreeClosure::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_element_of_impl_corpus_type_tuple_tuple(
    domain: *const MapImplNumType,
    corpus_value: *const TupleTuple<tuple_1_4>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplNumType::get_printer(domain);
    MappedPrinter::<ConstructorOfClosureValType<AggregateOfImpl_2>, TupleAggregateOfImpl<AggregateOfImpl_2>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_i32_tuple_constructor_of_closure(
    domain: *const MapImplI32InRangeImpl,
    corpus_value: *const tuple<i32, i32, tuple_1_3>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplI32InRangeImpl::get_printer(domain);
    MappedPrinter::<ConstructorOfClosureFuzzBinopOp, TupleI32InRangeImpl>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_variant(
    domain: *const MapImplSharedFlag,
    corpus_value: *const TupleElementOfImplCorpusTypeVariant,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplSharedFlag::get_printer(domain);
    MappedPrinter::<ConstructorOfClosureRefType, TupleGenericKind>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_tuple_variant(
    domain: *const MapImplNumTypeVariant,
    corpus_value: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplNumTypeVariant::get_printer(domain);
    MappedPrinter::<ConstructorOfClosureValType<VariantOfImplNumType>, TupleNumTypeVariant>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_string_list(
    domain: *const MapImplStringMap,
    corpus_value: *const TupleList<
        list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    >,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplStringMap::get_printer(domain);
    MappedPrinter::<Option<unsafe fn(*mut Value, *const MapValueString)>, TupleStringMap>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_copyable_any_list(
    domain: *const MapImplValueVector,
    corpus_value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplValueVector::get_printer(domain);
    MappedPrinterFn::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_copyable_any_tuple(
    domain: *const MapImplValue,
    corpus_value: *const TupleCopyableAny,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = MapImplValue::get_printer(domain);
    MappedPrinter::<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_variant<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    domain: *const Domain,
    corpus_value: *const variant_2<__traits<T, U>, V>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter_3<W>,
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits<T, U>, V>>>: CallWithUsize<
            *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits<T, U>, V>>)>,
            (),
            (),
            (),
            (),
            (),
        >,
{
    let printer = <Domain as GetPrinter_3<W>>::get_printer(domain);
    VariantPrinter::<W>::print_corpus_value_2::<T, U, V>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_u32(
    domain: *const ReversibleMapImplArbitraryFloat32Closure,
    corpus_value: *const tuple_1_5,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImplArbitraryFloat32Closure::get_printer(domain);
    MappedPrinter::<ArbitraryFloat32Closure, TupleU32ArbitraryImpl>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub unsafe fn print_value_i32_array(
    domain: *const ReversibleMapImplArbitrarySimdClosure,
    corpus_value: *const TupleArray<array<i32, 4>>,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ReversibleMapImplArbitrarySimdClosure::get_printer(domain);
    MappedPrinter::<ArbitrarySimdClosure, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>::print_corpus_value(
        &raw const printer,
        corpus_value,
        out,
        mode,
    );
}

pub trait PrintCorpusValueCopyableAny<T, const N: usize, U, V>: Sized {
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueWithVal<T>: Sized {
    unsafe fn print_corpus_value(this: *const Self, val: *const T, out: FormatRawSink, mode: PrintMode);
}

impl<T: Copy> PrintValue<*const CopyableAny, (), (), (), (), 0> for *const Domain<T> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<Domain<T>, CopyableAny, GenericPrinter, (), (), (), (), 0>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const IndirectDomain as PrintValue<*const CopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<IndirectDomain, CopyableAny, GenericPrinter, (), (), (), (), 0>);
rt::forward!(*const OwningDomain as PrintValue<*const CopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<OwningDomain, CopyableAny, GenericPrinter, (), (), (), (), 0>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, const N: usize>
    PrintValue<*const T, Z, T2, T2_2, T2_3, N>
    for *const AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>
where
    AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>: domain_type_erasure::GetPrinter<
            AggregatePrinter<
                AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
                tuple_4<V, W, X, Y>,
            >,
        >,
    *const T: BindAggregate<tuple_4<*const Z, *const T2, *const T2_2, *const T2_3>>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
                V,
                W,
                X,
                Y,
            >,
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
                V,
                W,
                X,
                Y,
            >,
        >,
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
        tuple_4<V, W, X, Y>,
        tuple_4<*const Z, *const T2, *const T2_2, *const T2_3>,
    >: CallWith3Values_2<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
            N,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const T, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<
            AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
            T,
            AggregatePrinter<
                AggregateOfImpl4<U, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, T>,
                tuple_4<V, W, X, Y>,
            >,
            Z,
            T2,
            T2_2,
            T2_3,
            N,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplU8InRangeImplU8 as PrintValue<*const array<u8, 16>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplSimd128 as PrintValue<*const TupleCopyableAnyCopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleCopyableAnyCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny, AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplSimd128DomainSimd128 as PrintValue<*const tuple<CopyableAny, CopyableAny, CopyableAny>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<CopyableAny, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplSimd128DomainSimd128, tuple<CopyableAny, CopyableAny, CopyableAny>, AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplStringValue as PrintValue<*const TupleStringBasicStringCopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny, AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplU8SequenceContainerOfImplI32 as PrintValue<*const TupleI32I32U8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI32I32U8, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8, AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplI32Set as PrintValue<*const TupleListList<list<i32, allocator<i32>>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleListList<list<i32, allocator<i32>>>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplI32Set, TupleListList<list<i32, allocator<i32>>>, AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl>, (), (), (), (), 0>);

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    PrintValue<*const T, (), (), (), (), 0>
    for *const AggregateOfImpl<
        U,
        N,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        T,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
    >
where
    AggregateOfImpl<
        U,
        N,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        T,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
    >: domain_type_erasure::GetPrinter<
            AggregatePrinter<
                AggregateOfImpl<
                    U,
                    N,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    T,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
                >,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
            >,
        >,
    AggregatePrinter<
        AggregateOfImpl<
            U,
            N,
            SequenceContainerOfImpl<V, W, X, Y, Z>,
            SequenceContainerOfImpl<V, W, X, Y, Z>,
            T,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
        >,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
    >: PrintFormattedAggregateValue<T, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    U,
                    N,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    T,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
                >,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    U,
                    N,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    T,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
                >,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const T, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<
            AggregateOfImpl<
                U,
                N,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
                SequenceContainerOfImpl<V, W, X, Y, Z>,
                T,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
            >,
            T,
            AggregatePrinter<
                AggregateOfImpl<
                    U,
                    N,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    SequenceContainerOfImpl<V, W, X, Y, Z>,
                    T,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
                >,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
            >,
            (),
            (),
            (),
            (),
            0,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValue<*const tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), 0>
    for *const AggregateOfImpl3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >
where
    AggregateOfImpl3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >: domain_type_erasure::GetPrinter<
            AggregatePrinter<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
            >,
        >,
    AggregatePrinter<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
    >: PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
            >,
            AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_2::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<ASTNode, CopyableAny, CopyableAny>,
            AggregatePrinter<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
            >,
            (),
            (),
            (),
            (),
            0,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplStringStringBasicString as PrintValue<*const TupleStringBasicStringI8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8, AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplFn as PrintValue<*const TupleTuple<TupleCopyableAny>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleTuple<TupleCopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplFn, TupleTuple<TupleCopyableAny>, AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl>, (), (), (), (), 0>);

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>
    PrintValue<*const TupleList<list<T, allocator<T>>>, (), (), (), (), 0>
    for *const AggregateOfImpl1<
        U,
        N,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
        TupleList<list<T, allocator<T>>>,
    >
where
    AggregateOfImpl1<
        U,
        N,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
        TupleList<list<T, allocator<T>>>,
    >: domain_type_erasure::GetPrinter<
            AggregatePrinter<
                AggregateOfImpl1<
                    U,
                    N,
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                    TupleList<list<T, allocator<T>>>,
                >,
                TupleVector<SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>>,
            >,
        >,
    AggregatePrinter<
        AggregateOfImpl1<
            U,
            N,
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
            TupleList<list<T, allocator<T>>>,
        >,
        TupleVector<SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>>,
    >: PrintFormattedAggregateValue<TupleList<list<T, allocator<T>>>, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<
                AggregateOfImpl1<
                    U,
                    N,
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                    TupleList<list<T, allocator<T>>>,
                >,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
            >,
            AggregatePrinterPrintCorpusValueClosure_2<
                AggregateOfImpl1<
                    U,
                    N,
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                    TupleList<list<T, allocator<T>>>,
                >,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleList<list<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_2::<
            AggregateOfImpl1<
                U,
                N,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                TupleList<list<T, allocator<T>>>,
            >,
            TupleList<list<T, allocator<T>>>,
            AggregatePrinter<
                AggregateOfImpl1<
                    U,
                    N,
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                    TupleList<list<T, allocator<T>>>,
                >,
                TupleVector<SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>>,
            >,
            (),
            (),
            (),
            (),
            0,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, const N: i32, V: Copy> PrintValue<*const T, (), (), (), (), 0>
    for *const AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>
where
    AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>: domain_type_erasure::GetPrinter<
            AggregatePrinter<AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>, TupleAggregateOfImpl<V>>,
        >,
    AggregatePrinter<AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>, TupleAggregateOfImpl<V>>:
        PrintFormattedAggregateValue<T, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>, V>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>, V>,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const T, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<
            AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>,
            T,
            AggregatePrinter<AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>, TupleAggregateOfImpl<V>>,
            (),
            (),
            (),
            (),
            0,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplWasmOpcodeElementOfImplSimd128 as PrintValue<*const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128>, (), (), (), (), 0>);
rt::forward!(*const AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as PrintValue<*const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>, (), (), (), (), 0>);

impl<T: Copy> PrintValue<*const CopyableAny, (), (), (), (), 0> for *const FilterImpl<T> {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<FilterImpl<T>, CopyableAny, GenericPrinter, (), (), (), (), 0>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplI32 as PrintValue<*const tuple_1_3, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_3, out: FormatRawSink, mode: PrintMode) = print_value_tuple_3::<tuple_1_3, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>, tuple_1_3, TupleInRangeImpl<InRangeImpl<i32>>, i32>);
rt::forward!(*const AggregateOfImpl_2 as PrintValue<*const tuple_1_4, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_4, out: FormatRawSink, mode: PrintMode) = print_value_tuple_3::<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>, tuple_1_4, TupleValueTypeElementOfImpl, ElementOfImplCorpusType>);
rt::forward!(*const AggregateOfImplI32Vector as PrintValue<*const TupleI32VectorI32, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI32VectorI32, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<TupleI32VectorI32, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImplI32, InRangeImpl<i32>, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl, vector<i32, allocator<i32>>, i32>);
rt::forward!(*const AggregateOfImplConstructorOfClosure as PrintValue<*const TupleElementOfImplCorpusTypeVariantVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantVariant, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<FieldType, { RequireCustomCorpusType::Yes as i32 }, OneOfImplConstructorOfClosure, ArbitraryImplBool, TupleElementOfImplCorpusTypeVariantVariant, TupleConstructorOfClosureOneOfImpl, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>);
rt::forward!(*const AggregateOfImplSubType as PrintValue<*const TupleVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleVariant, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<RecursionGroup, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>, TupleVariant, TupleSubTypeSequenceContainerOfImpl, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, ElementOfImplCorpusType>);
rt::forward!(*const AggregateOfImplFloat32 as PrintValue<*const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_wasm_opcode);
rt::forward!(*const AggregateOfImplWasmOpcode as PrintValue<*const TupleElementOfImplCorpusTypeCopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_wasm_opcode_2);
rt::forward!(*const AggregateOfImplDriverActionKind as PrintValue<*const TupleElementOfImplCorpusTypeU8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8, TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>, DriverActionSpec>);
rt::forward!(*const AggregateOfImplU8 as PrintValue<*const TupleU8ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplU8, TupleU8ElementOfImplCorpusType, TupleU8ArbitraryImpl, EdgeSpec>);
rt::forward!(*const AggregateOfImplOpKind as PrintValue<*const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplOpKind, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, TupleWrapperKind, StmtSpec>);
rt::forward!(*const AggregateOfImplU8ArbitraryImpl as PrintValue<*const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplU8ArbitraryImpl, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, TupleThenSettleKind, ThenExportSpec>);
rt::forward!(*const AggregateOfImplDriverActionSpec as PrintValue<*const TupleU8ListTupleU8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ListTupleU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple_list::<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8, tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>, ModuleGraphSpec>);
rt::forward!(*const AggregateOfImplU8InRangeImplSourceModuleSpec as PrintValue<*const TupleU8ListU8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ListU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple_list::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8, TupleEdgeSpecSequenceContainerOfImpl, SourceModuleSpec>);
rt::forward!(*const ArbitraryImplBool as PrintValue<bool, (), (), (), (), 0>: print_value(domain: Self, corpus_value: bool, out: FormatRawSink, mode: PrintMode) = print_value_5::<ArbitraryImplBool, bool, IntegralPrinter, VectorBool>);
rt::forward!(*const ArbitraryImpl<i8> as PrintValue<i8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) = print_value_5::<ArbitraryImpl<i8>, i8, IntegralPrinter, vector<i8, allocator<i8>>>);
rt::forward!(*const ArbitraryImplF64 as PrintValue<f64, (), (), (), (), 0>: print_value(domain: Self, corpus_value: f64, out: FormatRawSink, mode: PrintMode) = print_value_5::<ArbitraryImplF64, f64, FloatingPrinter, vector<f64, allocator<f64>>>);
rt::forward!(*const InRangeImpl<i8> as PrintValue<i8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) = print_value_5::<InRangeImpl<i8>, i8, IntegralPrinter, vector<i8, allocator<i8>>>);
rt::forward!(*const ArbitraryImpl<i32> as PrintValue<i32, (), (), (), (), 0>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<i32>, i32>);
rt::forward!(*const ArbitraryImpl<u8> as PrintValue<u8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<u8>, u8>);
rt::forward!(*const ArbitraryImpl<u32> as PrintValue<u32, (), (), (), (), 0>: print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<u32>, u32>);
rt::forward!(*const ArbitraryImpl<u16> as PrintValue<u16, (), (), (), (), 0>: print_value(domain: Self, corpus_value: u16, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<u16>, u16>);
rt::forward!(*const InRangeImpl<i32> as PrintValue<i32, (), (), (), (), 0>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value::<InRangeImpl<i32>, i32>);
rt::forward!(*const InRangeImpl<u8> as PrintValue<u8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) = print_value::<InRangeImpl<u8>, u8>);
rt::forward!(*const InRangeImpl<u32> as PrintValue<u32, (), (), (), (), 0>: print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) = print_value::<InRangeImpl<u32>, u32>);
rt::forward!(*const ArbitraryImplString as PrintValue<*const string, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const string, out: FormatRawSink, mode: PrintMode) = print_value_6::<ArbitraryImplString, string, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(*const SequenceContainerOfImplI8ArbitraryImpl as PrintValue<*const string, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const string, out: FormatRawSink, mode: PrintMode) = print_value_6::<SequenceContainerOfImplI8ArbitraryImpl, string, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(*const SequenceContainerOfImplI8InRangeImpl as PrintValue<*const string, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const string, out: FormatRawSink, mode: PrintMode) = print_value_6::<SequenceContainerOfImplI8InRangeImpl, string, string, InRangeImpl<i8>, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(*const SequenceContainerOfImplU8 as PrintValue<*const vector<u8, allocator<u8>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const vector<u8, allocator<u8>>, out: FormatRawSink, mode: PrintMode) = print_value_6::<SequenceContainerOfImplU8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, ArbitraryImpl<u8>, ContainerDictionary<vector<u8, allocator<u8>>>, OptionalU8DictionaryEntry>);

impl<T: Copy, U: Copy, V: Copy> PrintValue<*const list<T, allocator<T>>, (), (), (), (), 0>
    for *const SequenceContainerOfImpl<
        vector<u8, allocator<u8>>,
        MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
        list<T, allocator<T>>,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            list<T, allocator<T>>,
        >,
        vector<u8, allocator<u8>>,
        MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
        list<T, allocator<T>>,
    >: domain_base::GetValue<vector<u8, allocator<u8>>, list<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_6::<
            SequenceContainerOfImpl<
                vector<u8, allocator<u8>>,
                MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            bool,
            optional<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as PrintValue<*const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, MapValueString, AggregateOfImplStringValue, bool, optional<bool>>);

impl<T: Copy> PrintValue<*const list<CopyableAny, allocator<CopyableAny>>, (), (), (), (), 0>
    for *const SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<CopyableAny, allocator<CopyableAny>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_3::<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            list<CopyableAny, allocator<CopyableAny>>,
            vector<T, allocator<T>>,
            Domain<T>,
            bool,
            optional<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const SequenceContainerOfImplI32 as PrintValue<*const vector<i32, allocator<i32>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const vector<i32, allocator<i32>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplI32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, InRangeImpl<i32>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry>);
rt::forward!(*const SequenceContainerOfImplU16 as PrintValue<*const vector<u16, allocator<u16>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const vector<u16, allocator<u16>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplU16, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, ArbitraryImpl<u16>, ContainerDictionary<vector<u16, allocator<u16>>>, OptionalU16DictionaryEntry>);

impl<T: Copy, U: Copy, V: Copy> PrintValue<*const list<T, allocator<T>>, (), (), (), (), 0>
    for *const SequenceContainerOfImpl<
        vector<u16, allocator<u16>>,
        MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
        list<T, allocator<T>>,
    >
where
    *const MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>: PrintValue<*const T, (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_3::<
            SequenceContainerOfImpl<
                vector<u16, allocator<u16>>,
                MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
            bool,
            optional<bool>,
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> PrintValue<*const list<T, allocator<T>>, (), (), (), (), 0>
    for *const SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
        list<T, allocator<T>>,
    >
where
    *const AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>:
        PrintValue<*const T, (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_3::<
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
                list<T, allocator<T>>,
            >,
            list<T, allocator<T>>,
            vector<U, allocator<U>>,
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            bool,
            optional<bool>,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const SequenceContainerOfImplSourceModuleSpec as PrintValue<*const list<TupleU8ListU8, allocator<TupleU8ListU8>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleU8ListU8, allocator<TupleU8ListU8>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplSourceModuleSpec, list<TupleU8ListU8, allocator<TupleU8ListU8>>, vector<SourceModuleSpec, allocator<SourceModuleSpec>>, AggregateOfImplU8InRangeImplSourceModuleSpec, bool, optional<bool>>);
rt::forward!(*const SequenceContainerOfImplStmtSpec as PrintValue<*const ListElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const ListElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplStmtSpec, ListElementOfImplCorpusType, vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, bool, optional<bool>>);
rt::forward!(*const SequenceContainerOfImplRecursionGroup as PrintValue<*const list<VariantVariant, allocator<VariantVariant>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<VariantVariant, allocator<VariantVariant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplRecursionGroup, list<VariantVariant, allocator<VariantVariant>>, vector<RecursionGroup, allocator<RecursionGroup>>, OneOfImplRecursionGroup, bool, optional<bool>>);
rt::forward!(*const SequenceContainerOfImplConstructorOfClosureSubType as PrintValue<*const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplConstructorOfClosureSubType, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, vector<SubType, allocator<SubType>>, MapImplBoolArbitraryImpl, bool, optional<bool>>);
rt::forward!(*const SequenceContainerOfImplConstructorOfClosureValType as PrintValue<*const list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplConstructorOfClosureValType, list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, vector<ValType, allocator<ValType>>, MapImplNumTypeVariant, bool, optional<bool>>);
rt::forward!(*const AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> as PrintValue<*const list<i32, allocator<i32>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<i32, allocator<i32>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, i32, SetI32Allocator, InRangeImpl<i32>>);
rt::forward!(*const SequenceContainerOfImplSyntheticModuleKind as PrintValue<*const list<ElementOfImplCorpusType, allocator<usize>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const list<ElementOfImplCorpusType, allocator<usize>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<SequenceContainerOfImplSyntheticModuleKind, ElementOfImplCorpusType, vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, ElementOfImpl<SyntheticModuleKind>>);
rt::forward!(*const BitFlagCombinationOfImpl as PrintValue<Flag, (), (), (), (), 0>: print_value(domain: Self, corpus_value: Flag, out: FormatRawSink, mode: PrintMode) = print_value_flag);
rt::forward!(*const ElementOfImpl<Value> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_3::<Value>);
rt::forward!(*const ElementOfImpl<vector<u16, allocator<u16>>> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_3::<vector<u16, allocator<u16>>>);
rt::forward!(*const ElementOfImpl<bool, VectorBool> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_4::<bool, VectorBool>);
rt::forward!(*const ElementOfImpl<i8> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_4::<i8, vector<i8, allocator<i8>>>);
rt::forward!(*const ElementOfImpl<i32> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<i32>);
rt::forward!(*const ElementOfImpl<DefaultExportKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<DefaultExportKind>);
rt::forward!(*const ElementOfImpl<DriverActionKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<DriverActionKind>);
rt::forward!(*const ElementOfImpl<EdgeKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<EdgeKind>);
rt::forward!(*const ElementOfImpl<OpKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<OpKind>);
rt::forward!(*const ElementOfImpl<SyntheticModuleKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<SyntheticModuleKind>);
rt::forward!(*const ElementOfImpl<ThenSettleKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<ThenSettleKind>);
rt::forward!(*const ElementOfImpl<WrapperKind> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<WrapperKind>);
rt::forward!(*const ElementOfImpl<Nullability> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<Nullability>);
rt::forward!(*const ElementOfImpl<vector<u8, allocator<u8>>> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_7::<ElementOfImpl<vector<u8, allocator<u8>>>, ElementOfImplCorpusType, vector<u8, allocator<u8>>>);
rt::forward!(*const InRegexpImpl as PrintValue<*const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, out: FormatRawSink, mode: PrintMode) = print_value_7::<InRegexpImpl, *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, string>);
rt::forward!(*const InGrammarImpl as PrintValue<*const ASTNode, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const ASTNode, out: FormatRawSink, mode: PrintMode) = print_value_7::<InGrammarImpl, *const ASTNode, string>);
rt::forward!(*const ElementOfImpl<u32> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_u32);
rt::forward!(*const ElementOfImpl<SharedFlag> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<SharedFlag, UnknownPrinter>);
rt::forward!(*const ElementOfImpl<FuzzExtMulPairwiseTree> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>);
rt::forward!(*const ElementOfImpl<ValueType> as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<ValueType, AutodetectAggregatePrinter>);
rt::forward!(*const ElementOfImplGenericKind as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_generic_kind);
rt::forward!(*const ElementOfImplWasmOpcode as PrintValue<ElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_wasm_opcode);
rt::forward!(*const MapImplBool as PrintValue<*const TupleBool, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleBool, out: FormatRawSink, mode: PrintMode) = print_value_4::<MapImplBool, TupleBool, MappedPrinter<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl>, 0, ArbitraryImplBool, VectorBool>);
rt::forward!(*const MapImplF64 as PrintValue<*const TupleF64, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleF64, out: FormatRawSink, mode: PrintMode) = print_value_4::<MapImplF64, TupleF64, MappedPrinter<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl>, 0, ArbitraryImplF64, vector<f64, allocator<f64>>>);
rt::forward!(*const MapImplBoolArbitraryImpl as PrintValue<*const TupleElementOfImplCorpusTypeVariantList, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantList, out: FormatRawSink, mode: PrintMode) = print_value_4::<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList, MappedPrinterConstructorOfClosure, 0, (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    PrintValue<*const variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>, (), (), (), (), 0>
    for *const OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>
where
    SwitchClosure<
        4,
        VariantPrinterPrintCorpusValueClosure<
            tuple_4<Y, Z, T2, T2_2>,
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        >,
    >: CallWith3Values<
        *const Option<
            unsafe fn(
                *mut VariantPrinterPrintCorpusValueClosure<
                    tuple_4<Y, Z, T2, T2_2>,
                    variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_4::<
            OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
            VariantPrinter<tuple_4<Y, Z, T2, T2_2>>,
            4,
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    PrintValue<*const variant<__traits_3<T, U, V>, W>, (), (), (), (), 0>
    for *const OneOfImplMapImpl<X, Y, Z, T2, T, U, V, W>
where
    SwitchClosure<3, VariantPrinterPrintCorpusValueClosure<tuple<X, Y, Z>, variant<__traits_3<T, U, V>, W>>>:
        CallWith2Values<
            *const Option<
                unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<tuple<X, Y, Z>, variant<__traits_3<T, U, V>, W>>),
            >,
        >,
    variant<__traits_3<T, U, V>, W>: Index,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const variant<__traits_3<T, U, V>, W>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_4::<
            OneOfImplMapImpl<X, Y, Z, T2, T, U, V, W>,
            variant<__traits_3<T, U, V>, W>,
            VariantPrinter<tuple<X, Y, Z>>,
            3,
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const OneOfImplRecursionGroup as PrintValue<*const VariantVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const VariantVariant, out: FormatRawSink, mode: PrintMode) = print_value_4::<OneOfImplRecursionGroup, VariantVariant, VariantPrinter<TupleRecursionGroup>, 2, (), ()>);
rt::forward!(*const OneOfImplConstructorOfClosure as PrintValue<*const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, out: FormatRawSink, mode: PrintMode) = print_value_4::<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, VariantPrinter<TupleConstructorOfClosure>, 2, (), ()>);
rt::forward!(*const VariantOfImplFunctionType as PrintValue<*const VariantElementOfImplCorpusType, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const VariantElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_4::<VariantOfImplFunctionType, VariantElementOfImplCorpusType, VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>>, 3, (), ()>);
rt::forward!(*const VariantOfImplNumType as PrintValue<*const variant_3<8, CopyAssignmentElementOfImplCorpusType>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>, out: FormatRawSink, mode: PrintMode) = print_value_4::<VariantOfImplNumType, variant_3<8, CopyAssignmentElementOfImplCorpusType>, VariantPrinter<TupleNumTypeAggregateOfImpl>, 2, (), ()>);
rt::forward!(*const MapImplStringBasicString as PrintValue<*const TupleStringBasicStringI8, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode) = print_value_string);
rt::forward!(*const MapImplFlag as PrintValue<*const TupleFlagVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleFlagVariant, out: FormatRawSink, mode: PrintMode) = print_value_flag_variant);

impl<T: Copy> PrintValue<*const TupleI8, (), (), (), (), 0>
    for *const MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >
where
    ArbitraryBytesClosure<T>: Call<i8, T>,
    IntegralPrinter: PrintUserValueI32<T>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const TupleI8, out: FormatRawSink, mode: PrintMode) {
        print_value_i8_tuple::<T>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const MapImplI8InRangeImpl as PrintValue<*const TupleI8Variant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI8Variant, out: FormatRawSink, mode: PrintMode) = print_value_i8_variant);
rt::forward!(*const MapImplI8InRangeImpl_2 as PrintValue<*const TupleI8Variant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI8Variant, out: FormatRawSink, mode: PrintMode) = print_value_i8_variant_2);
rt::forward!(*const MapImplI32 as PrintValue<*const tuple_1_3, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_3, out: FormatRawSink, mode: PrintMode) = print_value_i32_tuple_arbitrary_binop_structure_closure);
rt::forward!(*const MapImplWasmOpcode as PrintValue<*const tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_ext_mul_pairwise_tree_closure);
rt::forward!(*const MapImplNumType as PrintValue<*const TupleTuple<tuple_1_4>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleTuple<tuple_1_4>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_tuple);
rt::forward!(*const MapImplI32InRangeImpl as PrintValue<*const tuple<i32, i32, tuple_1_3>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<i32, i32, tuple_1_3>, out: FormatRawSink, mode: PrintMode) = print_value_i32_tuple_constructor_of_closure);
rt::forward!(*const MapImplSharedFlag as PrintValue<*const TupleElementOfImplCorpusTypeVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariant, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_variant);
rt::forward!(*const MapImplNumTypeVariant as PrintValue<*const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_variant);
rt::forward!(*const MapImplStringMap as PrintValue<*const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, out: FormatRawSink, mode: PrintMode) = print_value_string_list);
rt::forward!(*const MapImplValueVector as PrintValue<*const TupleList<list<CopyableAny, allocator<CopyableAny>>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>, out: FormatRawSink, mode: PrintMode) = print_value_copyable_any_list);
rt::forward!(*const MapImplValue as PrintValue<*const TupleCopyableAny, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_copyable_any_tuple);
rt::forward!(*const OneOfImplFlag as PrintValue<*const variant_2<__traits<Flag, Flag>, UnionFlag>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_2<__traits<Flag, Flag>, UnionFlag>, out: FormatRawSink, mode: PrintMode) = print_value_variant::<OneOfImplFlag, Flag, Flag, UnionFlag, TupleFlagBitFlagCombinationOfImpl>);
rt::forward!(*const OneOfImplI32 as PrintValue<*const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, out: FormatRawSink, mode: PrintMode) = print_value_variant::<OneOfImplI32, ElementOfImplCorpusType, i32, UnionElementOfImplCorpusTypeI32, TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>);
rt::forward!(*const OneOfImplU32 as PrintValue<*const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, out: FormatRawSink, mode: PrintMode) = print_value_variant::<OneOfImplU32, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, TupleElementOfImplU32<ElementOfImpl<u32>>>);
rt::forward!(*const OneOfImplI8 as PrintValue<*const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, out: FormatRawSink, mode: PrintMode) = print_value_variant::<OneOfImplI8, i8, ElementOfImplCorpusType, UnionI8, TupleI8InRangeImpl>);
rt::forward!(*const VariantOfImplGenericKind as PrintValue<*const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, out: FormatRawSink, mode: PrintMode) = print_value_variant::<VariantOfImplGenericKind, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, TupleElementOfImplU32<ElementOfImplGenericKind>>);
rt::forward!(*const ReversibleMapImplArbitraryFloat32Closure as PrintValue<*const tuple_1_5, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_5, out: FormatRawSink, mode: PrintMode) = print_value_u32);
rt::forward!(*const ReversibleMapImplArbitrarySimdClosure as PrintValue<*const TupleArray<array<i32, 4>>, (), (), (), (), 0>: print_value(domain: Self, corpus_value: *const TupleArray<array<i32, 4>>, out: FormatRawSink, mode: PrintMode) = print_value_i32_array);
