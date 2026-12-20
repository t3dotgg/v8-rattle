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
    TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant, TupleGenericKind, TupleI32ArbitraryImplI32,
    TupleI32I32U8, TupleI32InRangeImpl, TupleI8Variant, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl,
    TupleSequenceContainerOfImpl, TupleSimd128DomainDomain, TupleThenSettleKind, TupleTuple, TupleU8ListTupleU8,
    TupleU8ListU8, TupleVector, TupleWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplWasmOpcode,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWrapperKind, tuple, tuple_1, tuple_13, tuple_1_3,
    tuple_1_4, tuple_1_5, tuple_2_2, tuple_4,
};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, VariantVariant, __copy_assignment, __traits_2, variant, variant_2,
    variant_3,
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
    TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple,
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl,
    TupleFnMapImpl, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl, TupleI8, TupleNumTypeVariant,
    TupleRecursionGroup, TupleSimd128Domain, TupleStringArbitraryImplString, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleStringMap,
    TupleSubTypeSequenceContainerOfImpl, TupleU32ArbitraryImpl, TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType,
    TupleU8Tuple, TupleValueDomain, TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcodeElementOfImplFloat32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplWasmOpcodeElementOfImplSimd128,
    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI8, OneOfImplRecursionGroup,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, NumType, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, domain_base, domain_type_erasure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplConstructorOfClosure,
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplFloat32, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32Vector, AggregateOfImplModuleGraphSpec,
    AggregateOfImplOpKind, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplStringStringBasicString, AggregateOfImplStringStringSequenceContainerOfImpl,
    AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2,
    BindAggregate, GetI32, GetI32Array, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, GetValue, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFlag, GetValueElementOfImplCorpusType, GetValueElementOfImplCorpusType_2, PrintUserValue,
    PrintUserValueI32, PrintUserValueI8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    PrintFormattedAggregateValue, PrintValue, PrintValueI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    Call, MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplF64, MapImplFlag, MapImplI32, MapImplI32InRangeImpl,
    MapImplI8, MapImplI8InRangeImpl, MapImplI8InRangeImpl_2, MapImplI8_2, MapImplNumType, MapImplNumTypeVariant,
    MapImplSharedFlag, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Index;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::ApplyIndex;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplNumType;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{CallWith3I_2, CallWithI, SwitchClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosureNo,
    AggregatePrinterPrintCorpusValueClosureNo_2, AggregatePrinterPrintCorpusValueClosure_2,
    AggregatePrinterPrintFormattedAggregateValueClosure_2, AutodetectAggregatePrinter, ContainerPrinter,
    FloatingPrinter, IntegralPrinter, MappedPrinter, MappedPrinterConstructorOfClosure,
    MappedPrinterExtMulPairwiseTreeClosure, MappedPrinterFn, StringPrinter, UnknownPrinter, VariantPrinter,
    VariantPrinterPrintCorpusValueClosure,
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

pub trait GetPrinter_4<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

pub trait GetPrinter_5: Sized {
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
pub unsafe fn print_value_2<
    Domain: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
    Z: Copy,
    T2: Copy,
>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: domain_type_erasure::GetPrinter<U>,
    U: PrintCorpusValue<T, V, W, Z, T2, N>,
{
    let printer = <Domain as domain_type_erasure::GetPrinter<U>>::get_printer(domain);
    <U as PrintCorpusValue<T, V, W, Z, T2, N>>::print_corpus_value(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_tuple_3<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>(
    domain: *const AggregateOfImpl1<T, N, U, V, W>,
    corpus_value: *const V,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl1<T, N, U, V, W>: domain_type_erasure::GetPrinter_3<W>,
    *const V: BindAggregate<tuple_1<*const X>>,
    *const U: PrintValueI32<X>,
    *const W: GetI32Array<U>,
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

pub unsafe fn print_value_tuple_2<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const M: usize,
>(
    domain: *const AggregateOfImpl<T, N, U, V, W, X>,
    corpus_value: *const W,
    out: FormatRawSink,
    mode: PrintMode,
) where
    AggregateOfImpl<T, N, U, V, W, X>: domain_type_erasure::GetPrinter_2<X>,
    *const W: BindAggregate<tuple_2_2<*const Y, *const Z>>,
    *const U: PrintValue<Y, T2, (), M>,
    *const X: GetI32<U, 0, U, V> + GetI32<V, 1, U, V>,
    *const V: PrintValueI32<Z>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>,
            AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>,
        >,
{
    let printer = <AggregateOfImpl<T, N, U, V, W, X> as domain_type_erasure::GetPrinter_2<X>>::get_printer(domain);
    AggregatePrinter::<AggregateOfImpl<T, N, U, V, W, X>, X>::print_corpus_value_3::<Y, Z, T2, M>(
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
    Domain: domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>> + aggregate_of_impl::GetValue<V, T, ()>,
    FormatArgImpl: Init<V>,
{
    let printer = <Domain as domain_type_erasure::GetPrinter<AggregatePrinter<Domain, U>>>::get_printer(domain);
    AggregatePrinter::<Domain, U>::print_corpus_value_list::<T, V>(&raw const printer, corpus_value, out, mode);
}

pub unsafe fn print_value_4<Domain: Copy, T: Copy, U: Copy, V: Copy>(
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
        DomainBase::<Domain, T, T, V, V>::get_value(domain as *const DomainBase<Domain, T, T, V, V>, corpus_value),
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
    corpus_value: *const string,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >::get_printer_2(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<
                    string,
                    T,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
    );
    {
        rt::temp!(t, string);
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::get_value(
            t.p(),
            domain
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        string,
                        T,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                    string,
                    T,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
            corpus_value,
        );
        printer.print_user_value_string(t.live(), out, mode);
    }
}

pub unsafe fn print_value_3<Domain: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ContainerPrinter<Domain, V>: PrintCorpusValueWithVal<T, Y, N>,
{
    let printer = ContainerOfImplBase::<Domain, U, V, T, W, X>::get_printer(
        domain as *const ContainerOfImplBase<Domain, U, V, T, W, X>,
    );
    <ContainerPrinter<Domain, V> as PrintCorpusValueWithVal<T, Y, N>>::print_corpus_value(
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
    *const V: PrintValueI32<T>,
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
    ElementOfImpl<T>: GetValueElementOfImplCorpusType_2<T>,
{
    let mut printer = <ElementOfImpl<T>>::get_printer_2(domain);
    {
        rt::temp!(t, T);
        <ElementOfImpl<T> as GetValueElementOfImplCorpusType_2<T>>::get_value(t.p(), domain, corpus_value);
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
    let printer = ElementOfImpl::<T, U>::get_printer(domain);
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
    let printer = <ElementOfImpl<T>>::get_printer(domain);
    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
        &raw const printer,
        <ElementOfImpl<T>>::get_value(domain, corpus_value),
        out,
        mode,
    );
}

pub unsafe fn print_value_element_of_impl_corpus_type_u8(
    domain: *const ElementOfImpl<vector<u8, allocator<u8>>>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) {
    let printer = <ElementOfImpl<vector<u8, allocator<u8>>>>::get_printer_u8(domain);
    {
        rt::temp!(t, vector<u8, allocator<u8>>);
        <ElementOfImpl<vector<u8, allocator<u8>>>>::get_value_u8(t.p(), domain, corpus_value);
        printer.print_user_value_u8(t.live(), out, mode);
    }
}

pub unsafe fn print_value_element_of_impl_corpus_type_element_of_impl_2<T: Copy, U: Copy>(
    domain: *const ElementOfImpl<T>,
    corpus_value: ElementOfImplCorpusType,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ElementOfImpl<T>: GetPrinter_4<U>,
    U: PrintUserValue<T>,
{
    let mut printer = <ElementOfImpl<T> as GetPrinter_4<U>>::get_printer(domain);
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

pub unsafe fn print_value_6<Domain: Copy, T: Copy>(
    domain: *const Domain,
    corpus_value: *const T,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter_5 + aggregate_of_impl::GetValue<string, T, ()>,
{
    let printer = <Domain as GetPrinter_5>::get_printer(domain);
    {
        rt::temp!(t, string);
        <Domain as aggregate_of_impl::GetValue<string, T, ()>>::get_value(t.p(), domain, corpus_value);
        printer.print_user_value_string(t.live(), out, mode);
    }
}

pub unsafe fn print_value_5<Domain: Copy, T: Copy, U: Copy, const N: usize, V: Copy, W: Copy>(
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

pub unsafe fn print_value_string_tuple(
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
    MappedPrinter::<ArbitraryFlagsClosure, TupleOneOfImpl<OneOfImplFlag>>::print_corpus_value(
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
    IntegralPrinter: PrintUserValueI32<T>,
    ArbitraryBytesClosure<T>: Call<i8, T>,
{
    let printer = MapImpl::<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >::get_printer(domain);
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

pub unsafe fn print_value_string_tuple_list(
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
    corpus_value: *const variant_2<__traits_2<T, U>, V>,
    out: FormatRawSink,
    mode: PrintMode,
) where
    Domain: GetPrinter_3<W>,
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits_2<T, U>, V>>>: CallWithI<
            *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits_2<T, U>, V>>)>,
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

pub unsafe fn print_value_u8<T: Copy, U: Copy, V: Copy, W: Copy>(
    domain: *const SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
    corpus_value: *const U,
    out: FormatRawSink,
    mode: PrintMode,
) where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
        vector<u8, allocator<u8>>,
        T,
        U,
        V,
        W,
    >: domain_base::GetValue<vector<u8, allocator<u8>>, U>,
{
    let printer = ContainerOfImplBase::<
        SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
        vector<u8, allocator<u8>>,
        T,
        U,
        V,
        W,
    >::get_printer_2(
        domain
            as *const ContainerOfImplBase<
                SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
                vector<u8, allocator<u8>>,
                T,
                U,
                V,
                W,
            >,
    );
    {
        rt::temp!(t, vector<u8, allocator<u8>>);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
            vector<u8, allocator<u8>>,
            T,
            U,
            V,
            W,
        > as domain_base::GetValue<vector<u8, allocator<u8>>, U>>::get_value(
            t.p(),
            domain
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
                    vector<u8, allocator<u8>>,
                    T,
                    U,
                    V,
                    W,
                >,
            corpus_value,
        );
        printer.print_user_value_u8(t.live(), out, mode);
    }
}

pub trait PrintCorpusValueCopyableAny<T, const N: usize, U, V>: Sized {
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintCorpusValueWithVal<T, U, const N: usize>: Sized {
    unsafe fn print_corpus_value(this: *const Self, val: *const T, out: FormatRawSink, mode: PrintMode);
}

impl<T: Copy> PrintValue<CopyableAny, (), (), 0> for *const T
where
    T: domain_type_erasure::GetPrinter<GenericPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<T, CopyableAny, GenericPrinter, (), (), (), (), 0, (), ()>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy, const M: usize> PrintValue<array<T, N>, V, W, M> for *const U
where
    U: domain_type_erasure::GetPrinter<AggregatePrinter<U, V>>,
    AggregatePrinter<U, V>: PrintCorpusValue<array<T, N>, W, W, W, W, M>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const array<T, N>, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<U, array<T, N>, AggregatePrinter<U, V>, W, W, W, W, M, W, W>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplSimd128 as PrintValue<TupleCopyableAnyCopyableAny, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleCopyableAnyCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny, AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain>, CopyableAny, CopyableAny, (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplSimd128DomainSimd128 as PrintValue<tuple<CopyableAny, CopyableAny, CopyableAny>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<CopyableAny, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplSimd128DomainSimd128, tuple<CopyableAny, CopyableAny, CopyableAny>, AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain>, (), (), (), (), 0, (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    PrintValue<tuple_4<T, U, V, W>, (), (), 0>
    for *const AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>
where
    AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>:
        domain_type_erasure::GetPrinter<
                AggregatePrinter<
                    AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
                    tuple_4<Y, Z, T2, T2_2>,
                >,
            >,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
                Y,
                Z,
                T2,
                T2_2,
            >,
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
                Y,
                Z,
                T2,
                T2_2,
            >,
        >,
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
        tuple_4<Y, Z, T2, T2_2>,
        tuple_4<*const T, *const U, *const V, *const W>,
    >: CallWith3I_2<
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
            0,
        >,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const tuple_4<T, U, V, W>, out: FormatRawSink, mode: PrintMode) {
        print_value_2::<
            AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
            tuple_4<T, U, V, W>,
            AggregatePrinter<
                AggregateOfImpl4<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
                tuple_4<Y, Z, T2, T2_2>,
            >,
            T,
            U,
            V,
            W,
            0,
            V,
            W,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplStringValue as PrintValue<TupleStringBasicStringCopyableAny, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny, AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue>, string, CopyableAny, (), (), 0, ArbitraryImpl<i8>, ()>);
rt::forward!(*const AggregateOfImplU8SequenceContainerOfImplI32 as PrintValue<TupleI32I32U8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI32I32U8, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8, AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32>, (), (), (), (), 0, (), ()>);

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy> PrintValue<TupleListList<list<T, allocator<T>>>, (), (), 0>
    for *const AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>
where
    AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>: domain_type_erasure::GetPrinter<
            AggregatePrinter<AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>, W>,
        >,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: New<
            *mut AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>,
                V,
                V,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>,
                V,
                V,
            >,
        >,
    *const V: PrintValue<list<T, allocator<T>>, (), (), 0>,
    *const W: GetI32<V, 0, V, V> + GetI32<V, 1, V, V>,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const TupleListList<list<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_2::<
            AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>,
            TupleListList<list<T, allocator<T>>>,
            AggregatePrinter<AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>, W>,
            list<T, allocator<T>>,
            list<T, allocator<T>>,
            (),
            (),
            0,
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplStringStringSequenceContainerOfImpl as PrintValue<TupleStringBasicStringString, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringString, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString, AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>>, string, string, (), (), 0, InRangeImpl<i8>, InRangeImpl<i8>>);

impl<T: Copy> PrintValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), (), 0>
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
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplStringStringBasicString as PrintValue<TupleStringBasicStringI8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8, AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString>, (), (), (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplFn as PrintValue<TupleTuple<TupleCopyableAny>, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleTuple<TupleCopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplFn, TupleTuple<TupleCopyableAny>, AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl>, (), (), (), (), 0, (), ()>);

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy> PrintValue<TupleList<list<T, allocator<T>>>, (), (), 0>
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
            (),
            (),
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AggregateOfImplModuleGraphSpec as PrintValue<TupleU8Tuple, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8Tuple, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplModuleGraphSpec, TupleU8Tuple, AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>, (), (), (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplWasmOpcodeElementOfImplSimd128 as PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128>, (), (), (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as PrintValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>, (), (), (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplYes as PrintValue<TupleElementOfImplCorpusTypeTuple, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeTuple, out: FormatRawSink, mode: PrintMode) = print_value_2::<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple, AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>, (), (), (), (), 0, (), ()>);
rt::forward!(*const AggregateOfImplI32 as PrintValue<tuple_1_3, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_3, out: FormatRawSink, mode: PrintMode) = print_value_tuple_3::<tuple_1_3, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>, tuple_1_3, TupleInRangeImpl<InRangeImpl<i32>>, i32>);
rt::forward!(*const AggregateOfImpl_2 as PrintValue<tuple_1_4, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_4, out: FormatRawSink, mode: PrintMode) = print_value_tuple_3::<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>, tuple_1_4, TupleValueTypeElementOfImpl, ElementOfImplCorpusType>);
rt::forward!(*const AggregateOfImplI32Vector as PrintValue<TupleI32VectorI32, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI32VectorI32, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<TupleI32VectorI32, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImplI32, InRangeImpl<i32>, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl, vector<i32, allocator<i32>>, i32, (), 0>);
rt::forward!(*const AggregateOfImplConstructorOfClosure as PrintValue<TupleElementOfImplCorpusTypeVariantVariant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantVariant, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<FieldType, { RequireCustomCorpusType::Yes as i32 }, OneOfImplConstructorOfClosure, ArbitraryImplBool, TupleElementOfImplCorpusTypeVariantVariant, TupleConstructorOfClosureOneOfImpl, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool, TupleConstructorOfClosure, 2>);
rt::forward!(*const AggregateOfImplSubType as PrintValue<TupleVariant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleVariant, out: FormatRawSink, mode: PrintMode) = print_value_tuple_2::<RecursionGroup, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>, TupleVariant, TupleSubTypeSequenceContainerOfImpl, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, ElementOfImplCorpusType, (), 0>);
rt::forward!(*const AggregateOfImplFloat32 as PrintValue<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_wasm_opcode);
rt::forward!(*const AggregateOfImplWasmOpcode as PrintValue<TupleElementOfImplCorpusTypeCopyableAny, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_wasm_opcode_2);
rt::forward!(*const AggregateOfImplDriverActionKind as PrintValue<TupleElementOfImplCorpusTypeU8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8, TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>, DriverActionSpec>);
rt::forward!(*const AggregateOfImplU8 as PrintValue<TupleU8ElementOfImplCorpusType, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplU8, TupleU8ElementOfImplCorpusType, TupleU8ArbitraryImpl, EdgeSpec>);
rt::forward!(*const AggregateOfImplOpKind as PrintValue<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplOpKind, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, TupleWrapperKind, StmtSpec>);
rt::forward!(*const AggregateOfImplU8ArbitraryImpl as PrintValue<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, out: FormatRawSink, mode: PrintMode) = print_value_tuple::<AggregateOfImplU8ArbitraryImpl, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, TupleThenSettleKind, ThenExportSpec>);
rt::forward!(*const AggregateOfImplDriverActionSpec as PrintValue<TupleU8ListTupleU8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ListTupleU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple_list::<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8, tuple<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>, ModuleGraphSpec>);
rt::forward!(*const AggregateOfImplU8InRangeImplSourceModuleSpec as PrintValue<TupleU8ListU8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleU8ListU8, out: FormatRawSink, mode: PrintMode) = print_value_tuple_list::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8, TupleEdgeSpecSequenceContainerOfImpl, SourceModuleSpec>);
rt::forward!(*const ArbitraryImplBool as PrintValueI32<bool>: print_value(domain: Self, corpus_value: bool, out: FormatRawSink, mode: PrintMode) = print_value_4::<ArbitraryImplBool, bool, IntegralPrinter, VectorBool>);

impl<T: Copy> PrintValueI32<i8> for *const T
where
    T: GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: i8, out: FormatRawSink, mode: PrintMode) {
        print_value_4::<T, i8, IntegralPrinter, vector<i8, allocator<i8>>>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const ArbitraryImplF64 as PrintValueI32<f64>: print_value(domain: Self, corpus_value: f64, out: FormatRawSink, mode: PrintMode) = print_value_4::<ArbitraryImplF64, f64, FloatingPrinter, vector<f64, allocator<f64>>>);
rt::forward!(*const ArbitraryImpl<i32> as PrintValueI32<i32>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<i32>, i32>);

impl<T: Copy> PrintValueI32<u8> for *const T
where
    T: GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: u8, out: FormatRawSink, mode: PrintMode) {
        print_value::<T, u8>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy> PrintValueI32<u32> for *const T
where
    T: GetPrinter<IntegralPrinter>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: u32, out: FormatRawSink, mode: PrintMode) {
        print_value::<T, u32>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const ArbitraryImpl<u16> as PrintValueI32<u16>: print_value(domain: Self, corpus_value: u16, out: FormatRawSink, mode: PrintMode) = print_value::<ArbitraryImpl<u16>, u16>);
rt::forward!(*const InRangeImpl<i32> as PrintValueI32<i32>: print_value(domain: Self, corpus_value: i32, out: FormatRawSink, mode: PrintMode) = print_value::<InRangeImpl<i32>, i32>);

impl<Domain: Copy, T: Copy> PrintValue<string, T, (), 0> for *const Domain {
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const string, out: FormatRawSink, mode: PrintMode) {
        print_value_string::<Domain, T>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as PrintValue<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, MapValueString, AggregateOfImplStringValue, bool, optional<bool>, (), 0>);

impl<T: Copy> PrintValue<list<CopyableAny, allocator<CopyableAny>>, (), (), 0>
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
            (),
            0,
        >(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const SequenceContainerOfImplI32 as PrintValue<vector<i32, allocator<i32>>, (), (), 0>: print_value(domain: Self, corpus_value: *const vector<i32, allocator<i32>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplI32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, InRangeImpl<i32>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry, (), 0>);
rt::forward!(*const SequenceContainerOfImplU16 as PrintValue<vector<u16, allocator<u16>>, (), (), 0>: print_value(domain: Self, corpus_value: *const vector<u16, allocator<u16>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplU16, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, ArbitraryImpl<u16>, ContainerDictionary<vector<u16, allocator<u16>>>, OptionalU16DictionaryEntry, (), 0>);
rt::forward!(*const SequenceContainerOfImplArbitraryBytesClosureU16 as PrintValue<list<TupleI8, allocator<TupleI8>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleI8, allocator<TupleI8>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplArbitraryBytesClosureU16, list<TupleI8, allocator<TupleI8>>, vector<u16, allocator<u16>>, MapImplI8_2, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl as PrintValue<list<TupleI8Variant, allocator<TupleI8Variant>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleI8Variant, allocator<TupleI8Variant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, list<TupleI8Variant, allocator<TupleI8Variant>>, vector<u16, allocator<u16>>, MapImplI8InRangeImpl_2, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplDriverActionSpec as PrintValue<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplDriverActionSpec, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, vector<DriverActionSpec, allocator<DriverActionSpec>>, AggregateOfImplDriverActionKind, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplEdgeSpec as PrintValue<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplEdgeSpec, list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, vector<EdgeSpec, allocator<EdgeSpec>>, AggregateOfImplU8, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplSourceModuleSpec as PrintValue<list<TupleU8ListU8, allocator<TupleU8ListU8>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleU8ListU8, allocator<TupleU8ListU8>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplSourceModuleSpec, list<TupleU8ListU8, allocator<TupleU8ListU8>>, vector<SourceModuleSpec, allocator<SourceModuleSpec>>, AggregateOfImplU8InRangeImplSourceModuleSpec, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplStmtSpec as PrintValue<ListElementOfImplCorpusType, (), (), 0>: print_value(domain: Self, corpus_value: *const ListElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplStmtSpec, ListElementOfImplCorpusType, vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplFieldType as PrintValue<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplFieldType, list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, vector<FieldType, allocator<FieldType>>, AggregateOfImplConstructorOfClosure, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplRecursionGroup as PrintValue<list<VariantVariant, allocator<VariantVariant>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<VariantVariant, allocator<VariantVariant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplRecursionGroup, list<VariantVariant, allocator<VariantVariant>>, vector<RecursionGroup, allocator<RecursionGroup>>, OneOfImplRecursionGroup, bool, optional<bool>, TupleRecursionGroup, 2>);
rt::forward!(*const SequenceContainerOfImplConstructorOfClosureSubType as PrintValue<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplConstructorOfClosureSubType, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, vector<SubType, allocator<SubType>>, MapImplBoolArbitraryImpl, bool, optional<bool>, (), 0>);
rt::forward!(*const SequenceContainerOfImplConstructorOfClosureValType as PrintValue<list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, out: FormatRawSink, mode: PrintMode) = print_value_3::<SequenceContainerOfImplConstructorOfClosureValType, list<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, allocator<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant>>, vector<ValType, allocator<ValType>>, MapImplNumTypeVariant, bool, optional<bool>, (), 0>);
rt::forward!(*const AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> as PrintValue<list<i32, allocator<i32>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<i32, allocator<i32>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, i32, SetI32Allocator, InRangeImpl<i32>>);
rt::forward!(*const SequenceContainerOfImplSyntheticModuleKind as PrintValue<list<ElementOfImplCorpusType, allocator<usize>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<ElementOfImplCorpusType, allocator<usize>>, out: FormatRawSink, mode: PrintMode) = print_value_list::<SequenceContainerOfImplSyntheticModuleKind, ElementOfImplCorpusType, vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, ElementOfImpl<SyntheticModuleKind>>);
rt::forward!(*const BitFlagCombinationOfImpl as PrintValueI32<Flag>: print_value(domain: Self, corpus_value: Flag, out: FormatRawSink, mode: PrintMode) = print_value_flag);
rt::forward!(*const ElementOfImpl<Value> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_3::<Value>);
rt::forward!(*const ElementOfImpl<vector<u16, allocator<u16>>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_3::<vector<u16, allocator<u16>>>);
rt::forward!(*const ElementOfImpl<bool, VectorBool> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_4::<bool, VectorBool>);
rt::forward!(*const ElementOfImpl<i8> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_4::<i8, vector<i8, allocator<i8>>>);
rt::forward!(*const ElementOfImpl<i32> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<i32>);
rt::forward!(*const ElementOfImpl<u32> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<u32>);
rt::forward!(*const ElementOfImpl<DefaultExportKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<DefaultExportKind>);
rt::forward!(*const ElementOfImpl<DriverActionKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<DriverActionKind>);
rt::forward!(*const ElementOfImpl<EdgeKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<EdgeKind>);
rt::forward!(*const ElementOfImpl<OpKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<OpKind>);
rt::forward!(*const ElementOfImpl<SyntheticModuleKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<SyntheticModuleKind>);
rt::forward!(*const ElementOfImpl<ThenSettleKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<ThenSettleKind>);
rt::forward!(*const ElementOfImpl<WrapperKind> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<WrapperKind>);
rt::forward!(*const ElementOfImpl<Nullability> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl::<Nullability>);
rt::forward!(*const ElementOfImpl<vector<u8, allocator<u8>>> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_u8);
rt::forward!(*const ElementOfImpl<SharedFlag> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<SharedFlag, UnknownPrinter>);
rt::forward!(*const ElementOfImpl<FuzzExtMulPairwiseTree> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>);
rt::forward!(*const ElementOfImpl<ValueType> as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_element_of_impl_2::<ValueType, AutodetectAggregatePrinter>);
rt::forward!(*const ElementOfImplGenericKind as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_generic_kind);
rt::forward!(*const ElementOfImplWasmOpcode as PrintValueI32<ElementOfImplCorpusType>: print_value(domain: Self, corpus_value: ElementOfImplCorpusType, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_wasm_opcode);
rt::forward!(*const InRegexpImpl as PrintValue<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, (), (), 0>: print_value(domain: Self, corpus_value: *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, out: FormatRawSink, mode: PrintMode) = print_value_6::<InRegexpImpl, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>);
rt::forward!(*const InGrammarImpl as PrintValue<ASTNode, (), (), 0>: print_value(domain: Self, corpus_value: *const ASTNode, out: FormatRawSink, mode: PrintMode) = print_value_6::<InGrammarImpl, ASTNode>);
rt::forward!(*const MapImplBool as PrintValue<TupleBool, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleBool, out: FormatRawSink, mode: PrintMode) = print_value_5::<MapImplBool, TupleBool, MappedPrinter<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl>, 0, ArbitraryImplBool, VectorBool>);
rt::forward!(*const MapImplF64 as PrintValue<TupleF64, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleF64, out: FormatRawSink, mode: PrintMode) = print_value_5::<MapImplF64, TupleF64, MappedPrinter<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl>, 0, ArbitraryImplF64, vector<f64, allocator<f64>>>);
rt::forward!(*const MapImplBoolArbitraryImpl as PrintValue<TupleElementOfImplCorpusTypeVariantList, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantList, out: FormatRawSink, mode: PrintMode) = print_value_5::<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList, MappedPrinterConstructorOfClosure, 0, (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> PrintValue<variant<T, U>, W, (), N> for *const V
where
    V: GetPrinter_2<VariantPrinter<W>>,
    SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<W, variant<T, U>>>: ApplyIndex<
            *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, variant<T, U>>)>,
            N,
            (),
            (),
            (),
            (),
            (),
        >,
    variant<T, U>: Index,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const variant<T, U>, out: FormatRawSink, mode: PrintMode) {
        print_value_5::<V, variant<T, U>, VariantPrinter<W>, N, (), ()>(domain, corpus_value, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> PrintValue<variant_3<8, __copy_assignment<T, U>>, W, (), N>
    for *const V
where
    V: GetPrinter_2<VariantPrinter<W>>,
    SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<W, variant_3<8, __copy_assignment<T, U>>>>: ApplyIndex<
            *const Option<
                unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, variant_3<8, __copy_assignment<T, U>>>),
            >,
            N,
            (),
            (),
            (),
            (),
            (),
        >,
    variant_3<8, __copy_assignment<T, U>>: Index,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const variant_3<8, __copy_assignment<T, U>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_5::<V, variant_3<8, __copy_assignment<T, U>>, VariantPrinter<W>, N, (), ()>(
            domain,
            corpus_value,
            out,
            mode,
        )
    }
}

rt::forward!(*const MapImplStringBasicString as PrintValue<TupleStringBasicStringI8, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode) = print_value_string_tuple);
rt::forward!(*const MapImplFlag as PrintValue<TupleFlagVariant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleFlagVariant, out: FormatRawSink, mode: PrintMode) = print_value_flag_variant);

impl<T: Copy> PrintValue<TupleI8, (), (), 0>
    for *const MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >
where
    IntegralPrinter: PrintUserValueI32<T>,
    ArbitraryBytesClosure<T>: Call<i8, T>,
{
    #[inline(always)]
    unsafe fn print_value(domain: Self, corpus_value: *const TupleI8, out: FormatRawSink, mode: PrintMode) {
        print_value_i8_tuple::<T>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const MapImplI8InRangeImpl as PrintValue<TupleI8Variant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI8Variant, out: FormatRawSink, mode: PrintMode) = print_value_i8_variant);
rt::forward!(*const MapImplI8InRangeImpl_2 as PrintValue<TupleI8Variant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleI8Variant, out: FormatRawSink, mode: PrintMode) = print_value_i8_variant_2);
rt::forward!(*const MapImplI32 as PrintValue<tuple_1_3, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_3, out: FormatRawSink, mode: PrintMode) = print_value_i32_tuple_arbitrary_binop_structure_closure);
rt::forward!(*const MapImplWasmOpcode as PrintValue<tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_ext_mul_pairwise_tree_closure);
rt::forward!(*const MapImplNumType as PrintValue<TupleTuple<tuple_1_4>, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleTuple<tuple_1_4>, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_tuple);
rt::forward!(*const MapImplI32InRangeImpl as PrintValue<tuple<i32, i32, tuple_1_3>, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple<i32, i32, tuple_1_3>, out: FormatRawSink, mode: PrintMode) = print_value_i32_tuple_constructor_of_closure);
rt::forward!(*const MapImplSharedFlag as PrintValue<TupleElementOfImplCorpusTypeVariant, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleElementOfImplCorpusTypeVariant, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_variant);
rt::forward!(*const MapImplNumTypeVariant as PrintValue<crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, (), (), 0>: print_value(domain: Self, corpus_value: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant, out: FormatRawSink, mode: PrintMode) = print_value_element_of_impl_corpus_type_tuple_variant);
rt::forward!(*const MapImplStringMap as PrintValue<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, out: FormatRawSink, mode: PrintMode) = print_value_string_tuple_list);
rt::forward!(*const MapImplValueVector as PrintValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>, out: FormatRawSink, mode: PrintMode) = print_value_copyable_any_list);
rt::forward!(*const MapImplValue as PrintValue<TupleCopyableAny, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleCopyableAny, out: FormatRawSink, mode: PrintMode) = print_value_copyable_any_tuple);

impl<T: Copy, U: Copy, V: Copy, Domain: Copy, W: Copy> PrintValue<variant_2<__traits_2<T, U>, V>, W, (), 0>
    for *const Domain
where
    Domain: GetPrinter_3<W>,
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits_2<T, U>, V>>>: CallWithI<
            *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<W, variant_2<__traits_2<T, U>, V>>)>,
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn print_value(
        domain: Self,
        corpus_value: *const variant_2<__traits_2<T, U>, V>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        print_value_variant::<Domain, T, U, V, W>(domain, corpus_value, out, mode)
    }
}

rt::forward!(*const ReversibleMapImplArbitraryFloat32Closure as PrintValue<tuple_1_5, (), (), 0>: print_value(domain: Self, corpus_value: *const tuple_1_5, out: FormatRawSink, mode: PrintMode) = print_value_u32);
rt::forward!(*const ReversibleMapImplArbitrarySimdClosure as PrintValue<TupleArray<array<i32, 4>>, (), (), 0>: print_value(domain: Self, corpus_value: *const TupleArray<array<i32, 4>>, out: FormatRawSink, mode: PrintMode) = print_value_i32_array);
rt::forward!(*const SequenceContainerOfImplU8 as PrintValue<vector<u8, allocator<u8>>, (), (), 0>: print_value(domain: Self, corpus_value: *const vector<u8, allocator<u8>>, out: FormatRawSink, mode: PrintMode) = print_value_u8::<ArbitraryImpl<u8>, vector<u8, allocator<u8>>, ContainerDictionary<vector<u8, allocator<u8>>>, OptionalU8DictionaryEntry>);
rt::forward!(*const SequenceContainerOfImplArbitraryBytesClosureU8 as PrintValue<list<TupleI8, allocator<TupleI8>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleI8, allocator<TupleI8>>, out: FormatRawSink, mode: PrintMode) = print_value_u8::<MapImplI8, list<TupleI8, allocator<TupleI8>>, bool, optional<bool>>);
rt::forward!(*const SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl as PrintValue<list<TupleI8Variant, allocator<TupleI8Variant>>, (), (), 0>: print_value(domain: Self, corpus_value: *const list<TupleI8Variant, allocator<TupleI8Variant>>, out: FormatRawSink, mode: PrintMode) = print_value_u8::<MapImplI8InRangeImpl, list<TupleI8Variant, allocator<TupleI8Variant>>, bool, optional<bool>>);
